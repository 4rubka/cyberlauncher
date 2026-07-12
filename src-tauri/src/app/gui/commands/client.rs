/*
 * This file is part of CyberLauncher
 *
 * Copyright (c) 2026 _4rubka_
 *
 * CyberLauncher is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * CyberLauncher is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with CyberLauncher. If not, see <https://www.gnu.org/licenses/>.
 */

use anyhow::anyhow;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{
    sync::{Arc, Mutex},
    thread,
};
use chrono::Utc;
use tauri::{Emitter, Manager, Window};
use tokio::fs;
use tracing::{error, info};
use uuid::Uuid;

use crate::app::client_api::{
    Build, Client, LaunchManifest, LoaderSubsystem, SubsystemSpecificData,
};
use crate::app::client_api::{LoaderMod, ModSource};
use crate::app::options::Options;
use crate::minecraft::java::JavaDistribution;
use crate::utils::sha1sum;
use crate::{app::gui::{AppState, RunnerInstance, ShareableWindow}, minecraft::{
    auth::{self, MinecraftAccount},
    launcher::{LauncherData, StartParameter},
    prelauncher,
    progress::ProgressUpdate,
}, HTTP_CLIENT, LAUNCHER_DIRECTORY};

/// CyberClient ships as a single, fixed build - there is no upstream branch/build
/// selection or recommended mod list to fetch. These constants describe the one
/// Minecraft/Fabric combination the bundled jar was built against (matches the
/// known-working PrismLauncher instance: MC 26.1.2, Fabric Loader 0.19.3).
const CYBERCLIENT_BRANCH: &str = "cyberclient";
const CYBERCLIENT_MC_VERSION: &str = "26.1.2";
const CYBERCLIENT_FABRIC_LOADER_VERSION: &str = "0.19.3";
const CYBERCLIENT_JRE_VERSION: u32 = 25;
const CYBERCLIENT_JAR_RESOURCE: &str = "cyberclient.jar";

/// Base URL of a self-hosted CyberAPI update server (see the `cyberapi/` project).
/// When set, the launcher fetches the newest CyberClient jar over the network on launch
/// (with the bundled jar as an offline fallback). Leave empty to always use the bundled
/// jar — nothing about the launcher requires a server to exist.
///
/// Example once you host it: "https://api.your-domain.com"
const CYBERCLIENT_UPDATE_API: &str = "";

/// Builds the launch manifest locally instead of fetching it from a version-distribution
/// API - CyberClient is not one of several branches/builds, it's the only thing this
/// launcher ever starts.
fn build_launch_manifest() -> LaunchManifest {
    LaunchManifest {
        build: Build {
            build_id: 0,
            commit_id: "local".to_string(),
            branch: CYBERCLIENT_BRANCH.to_string(),
            subsystem: "fabric".to_string(),
            lb_version: env!("CARGO_PKG_VERSION").to_string(),
            mc_version: CYBERCLIENT_MC_VERSION.to_string(),
            release: true,
            date: Utc::now(),
            message: "CyberClient".to_string(),
            url: String::new(),
            jre_distribution: JavaDistribution::Temurin,
            jre_version: CYBERCLIENT_JRE_VERSION,
            subsystem_specific_data: SubsystemSpecificData {
                fabric_api_version: String::new(),
                fabric_loader_version: CYBERCLIENT_FABRIC_LOADER_VERSION.to_string(),
                kotlin_version: String::new(),
                kotlin_mod_version: String::new(),
            },
        },
        subsystem: LoaderSubsystem::Fabric {
            manifest: "https://meta.fabricmc.net/v2/versions/loader/{MINECRAFT_VERSION}/{FABRIC_LOADER_VERSION}/profile/json".to_string(),
            mod_directory: "mods".to_string(),
        },
        mods: vec![LoaderMod {
            required: true,
            enabled: true,
            name: "CyberClient".to_string(),
            source: ModSource::Local {
                file_name: CYBERCLIENT_JAR_RESOURCE.to_string(),
            },
        }],
        repositories: BTreeMap::new(),
    }
}

/// Tauri's resource resolver assumes the executable lives inside a properly installed
/// bundle layout (an actual AppImage/.deb/.rpm install), which only exists after installing
/// one of those packages. When running the raw `cargo build`/`tauri dev` output directly -
/// which is how this launcher gets built and tested without going through a package manager
/// on this system - resources instead sit in a plain `resources/` folder next to the
/// executable, so fall back to that if the normal resolver comes up empty.
fn locate_bundled_jar(app_handle: &tauri::AppHandle) -> Result<PathBuf, String> {
    if let Ok(path) = app_handle
        .path()
        .resolve(CYBERCLIENT_JAR_RESOURCE, tauri::path::BaseDirectory::Resource)
    {
        if path.exists() {
            return Ok(path);
        }
    }

    let exe_relative = std::env::current_exe().ok().and_then(|exe| {
        exe.parent()
            .map(|dir| dir.join("resources").join(CYBERCLIENT_JAR_RESOURCE))
    });

    if let Some(path) = exe_relative {
        if path.exists() {
            return Ok(path);
        }
    }

    Err(format!(
        "Could not find the bundled {} next to the launcher executable or in its resource directory.",
        CYBERCLIENT_JAR_RESOURCE
    ))
}

#[derive(Deserialize)]
struct RemoteVersion {
    version: String,
    url: String,
    #[serde(default)]
    sha1: Option<String>,
}

/// Tries to fetch the newest CyberClient jar from a self-hosted CyberAPI and place it at
/// `dest`. Returns `true` if a network jar is now in place, `false` if we should fall back
/// to the bundled jar. Deliberately never hard-errors: any network/parse problem just means
/// "fall back", so the launcher still works fully offline.
async fn try_network_update(dest: &Path) -> bool {
    // The CYBERCLIENT_UPDATE_API env var overrides the compiled-in default, so the endpoint
    // can be changed (or enabled for testing) without rebuilding the launcher.
    let configured = std::env::var("CYBERCLIENT_UPDATE_API")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| CYBERCLIENT_UPDATE_API.to_string());
    let base = configured.trim().trim_end_matches('/');
    if base.is_empty() {
        return false; // no update server configured — bundled jar only
    }

    let meta_url = format!("{}/api/v1/version/latest", base);
    let meta: RemoteVersion = match HTTP_CLIENT
        .get(&meta_url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .and_then(|r| r.error_for_status())
    {
        Ok(r) => match r.json().await {
            Ok(m) => m,
            Err(e) => {
                info!("Update API returned unparseable metadata ({e}); using bundled jar");
                return false;
            }
        },
        Err(e) => {
            info!("Update API unreachable ({e}); using bundled jar");
            return false;
        }
    };

    // A build we can't verify is a build we won't run - require the server to advertise a
    // SHA1 rather than silently skipping the integrity check (which would let a compromised
    // or misconfigured update endpoint push an unverified jar straight into the game).
    let Some(remote_sha) = meta.sha1.clone() else {
        info!("Update API did not provide a SHA1 for v{}; using bundled jar", meta.version);
        return false;
    };

    // Already have this exact build cached? Skip the (large) download.
    if dest.exists() {
        if let Ok(local_sha) = sha1sum(&dest.to_path_buf()) {
            if local_sha == remote_sha {
                info!("CyberClient v{} already up to date", meta.version);
                return true;
            }
        }
    }

    info!("Downloading CyberClient v{} from {}", meta.version, meta.url);
    let bytes = match HTTP_CLIENT
        .get(&meta.url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
    {
        Ok(r) => match r.bytes().await {
            Ok(b) => b,
            Err(e) => {
                info!("Update download failed ({e}); using bundled jar");
                return false;
            }
        },
        Err(e) => {
            info!("Update download failed ({e}); using bundled jar");
            return false;
        }
    };

    if let Err(e) = fs::write(dest, &bytes).await {
        info!("Could not write updated jar ({e}); using bundled jar");
        return false;
    }

    // Verify integrity; a corrupt (or tampered) download must not be launched.
    match sha1sum(&dest.to_path_buf()) {
        Ok(local_sha) if local_sha == remote_sha => {}
        _ => {
            info!("Updated jar failed SHA1 check; falling back to bundled jar");
            let _ = fs::remove_file(dest).await;
            return false;
        }
    }

    true
}

/// Provisions the CyberClient jar into the custom-mods cache directory that
/// [ModSource::Local] resolves against, so the regular mod-copying pipeline in
/// `prelauncher::retrieve_and_copy_mods` picks it up like any other local mod.
///
/// Prefers a network update from a self-hosted CyberAPI (if [CYBERCLIENT_UPDATE_API] is
/// set and reachable); otherwise copies the jar bundled inside the launcher. Skips work
/// when the destination already matches (by SHA1) so re-launching doesn't rewrite 100+ MB.
async fn provision_client_jar(app_handle: &tauri::AppHandle, data_directory: &Path) -> Result<(), String> {
    let mod_custom_path = data_directory.join("custom_mods").join(format!(
        "{}-{}",
        CYBERCLIENT_BRANCH, CYBERCLIENT_MC_VERSION
    ));
    fs::create_dir_all(&mod_custom_path)
        .await
        .map_err(|e| format!("unable to create custom mods directory: {:?}", e))?;

    let dest_path = mod_custom_path.join(CYBERCLIENT_JAR_RESOURCE);

    // 1. Try the network update server (no-op if unconfigured or offline).
    if try_network_update(&dest_path).await {
        return Ok(());
    }

    // 2. Fall back to the jar bundled inside the launcher.
    let resource_path = locate_bundled_jar(app_handle)?;

    let needs_copy = if !dest_path.exists() {
        true
    } else {
        match (sha1sum(&resource_path), sha1sum(&dest_path)) {
            (Ok(a), Ok(b)) => a != b,
            _ => true,
        }
    };

    if needs_copy {
        info!("Installing bundled CyberClient jar to {:?}", dest_path);
        fs::copy(&resource_path, &dest_path)
            .await
            .map_err(|e| format!("unable to install bundled CyberClient jar: {:?}", e))?;
    }

    Ok(())
}

fn custom_mods_dir(branch: &str, mc_version: &str) -> PathBuf {
    LAUNCHER_DIRECTORY
        .data_dir()
        .join("custom_mods")
        .join(format!("{}-{}", branch, mc_version))
}

/// Resolves (and creates) the folder holding this build's additional Fabric mods, so the
/// frontend can hand it to `@tauri-apps/plugin-opener`'s `openPath` and pop it open in the
/// system file manager.
#[tauri::command]
pub(crate) async fn get_custom_mods_path(branch: String, mc_version: String) -> Result<String, String> {
    let path = custom_mods_dir(&branch, &mc_version);
    fs::create_dir_all(&path)
        .await
        .map_err(|e| format!("unable to create custom mods directory: {:?}", e))?;

    path.to_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "custom mods path is not valid UTF-8".to_string())
}

#[derive(Deserialize)]
struct ModrinthSearchResponse {
    hits: Vec<ModrinthSearchHit>,
}

#[derive(Deserialize)]
struct ModrinthSearchHit {
    project_id: String,
    title: String,
}

#[derive(Deserialize)]
struct ModrinthVersion {
    files: Vec<ModrinthVersionFile>,
}

#[derive(Deserialize)]
struct ModrinthVersionFile {
    url: String,
    filename: String,
    primary: bool,
}

/// Looks up a Fabric mod by name on Modrinth's public API and installs its build for this
/// launcher's fixed Minecraft version, if one is published. CyberClient's Minecraft version
/// is not something we control the availability of on Modrinth, so this can legitimately
/// come up empty - in that case we report it plainly rather than installing something that
/// might not actually load.
#[tauri::command]
pub(crate) async fn search_and_install_mod(
    query: String,
    branch: String,
    mc_version: String,
) -> Result<String, String> {
    let search: ModrinthSearchResponse = HTTP_CLIENT
        .get("https://api.modrinth.com/v2/search")
        .query(&[
            ("query", query.as_str()),
            ("facets", r#"[["project_type:mod"],["categories:fabric"]]"#),
            ("limit", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("Failed to reach Modrinth: {:?}", e))?
        .error_for_status()
        .map_err(|e| format!("Modrinth returned an error: {:?}", e))?
        .json()
        .await
        .map_err(|e| format!("Failed to parse Modrinth's response: {:?}", e))?;

    let hit = search
        .hits
        .into_iter()
        .next()
        .ok_or_else(|| format!("No Fabric mod found on Modrinth matching \"{}\".", query))?;

    let game_versions_param = format!(r#"["{}"]"#, mc_version);
    let versions: Vec<ModrinthVersion> = HTTP_CLIENT
        .get(format!(
            "https://api.modrinth.com/v2/project/{}/version",
            hit.project_id
        ))
        .query(&[
            ("loaders", r#"["fabric"]"#),
            ("game_versions", game_versions_param.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("Failed to reach Modrinth: {:?}", e))?
        .error_for_status()
        .map_err(|e| format!("Modrinth returned an error: {:?}", e))?
        .json()
        .await
        .map_err(|e| format!("Failed to parse Modrinth's response: {:?}", e))?;

    let file = versions
        .into_iter()
        .flat_map(|v| v.files)
        .find(|f| f.primary)
        .ok_or_else(|| {
            format!(
                "\"{}\" doesn't publish a Fabric build for Minecraft {} - install it manually from a jar instead.",
                hit.title, mc_version
            )
        })?;

    let bytes = HTTP_CLIENT
        .get(&file.url)
        .send()
        .await
        .map_err(|e| format!("Failed to download \"{}\": {:?}", hit.title, e))?
        .error_for_status()
        .map_err(|e| format!("Failed to download \"{}\": {:?}", hit.title, e))?
        .bytes()
        .await
        .map_err(|e| format!("Failed to read \"{}\": {:?}", hit.title, e))?;

    // `file.filename` comes from Modrinth's API response, not something we generated -
    // sanitize it before using it in a filesystem path so a crafted response (e.g. containing
    // "../..") can't write outside the mods directory.
    let safe_filename = sanitize_filename::sanitize(&file.filename);

    let mod_custom_path = custom_mods_dir(&branch, &mc_version);
    fs::create_dir_all(&mod_custom_path)
        .await
        .map_err(|e| format!("unable to create custom mods directory: {:?}", e))?;
    fs::write(mod_custom_path.join(&safe_filename), bytes)
        .await
        .map_err(|e| format!("unable to save \"{}\": {:?}", hit.title, e))?;

    Ok(hit.title)
}

#[tauri::command]
pub(crate) async fn get_custom_mods(
    branch: &str,
    mc_version: &str,
) -> Result<Vec<LoaderMod>, String> {
    let mod_cache_path = custom_mods_dir(branch, mc_version);

    if !mod_cache_path.exists() {
        return Ok(vec![]);
    }

    let mut mods = vec![];
    let mut mods_read = fs::read_dir(&mod_cache_path)
        .await
        .map_err(|e| format!("unable to read custom mods: {:?}", e))?;

    while let Some(entry) = mods_read
        .next_entry()
        .await
        .map_err(|e| format!("unable to read custom mods: {:?}", e))?
    {
        let file_type = entry
            .file_type()
            .await
            .map_err(|e| format!("unable to read custom mods: {:?}", e))?;
        let file_name = entry.file_name().to_str().unwrap().to_string();

        if file_type.is_file() && file_name.ends_with(".jar") {
            // todo: pull name from JAR manifest
            let file_name_without_extension = file_name.replace(".jar", "");

            mods.push(LoaderMod {
                required: false,
                enabled: true,
                name: file_name_without_extension,
                source: ModSource::Local { file_name },
            });
        }
    }

    Ok(mods)
}

#[tauri::command]
pub(crate) async fn install_custom_mod(
    branch: &str,
    mc_version: &str,
    path: PathBuf,
) -> Result<(), String> {
    let mod_cache_path = custom_mods_dir(branch, mc_version);

    if !mod_cache_path.exists() {
        fs::create_dir_all(&mod_cache_path).await.unwrap();
    }

    if let Some(file_name) = path.file_name() {
        let dest_path = mod_cache_path.join(file_name.to_str().unwrap());

        fs::copy(path, dest_path)
            .await
            .map_err(|e| format!("unable to copy custom mod: {:?}", e))?;
        return Ok(());
    }

    Err("unable to copy custom mod: invalid path".to_string())
}

#[tauri::command]
pub(crate) async fn delete_custom_mod(
    branch: &str,
    mc_version: &str,
    mod_name: &str,
) -> Result<(), String> {
    let mod_cache_path = custom_mods_dir(branch, mc_version);

    if !mod_cache_path.exists() {
        return Ok(());
    }

    let mod_path = mod_cache_path.join(mod_name);

    if mod_path.exists() {
        fs::remove_file(mod_path)
            .await
            .map_err(|e| format!("unable to delete custom mod: {:?}", e))?;
    }

    Ok(())
}

fn handle_stdout(window: &ShareableWindow, data: &[u8]) -> anyhow::Result<()> {
    let data = String::from_utf8(data.to_vec())?;
    if data.is_empty() {
        return Ok(()); // ignore empty lines
    }

    info!("{}", data.strip_suffix("\n").unwrap_or(&data));
    window
        .lock()
        .map_err(|_| anyhow!("Window lock is poisoned"))?
        .emit("process-output", data)?;
    Ok(())
}

fn handle_stderr(window: &ShareableWindow, data: &[u8]) -> anyhow::Result<()> {
    let data = String::from_utf8(data.to_vec())?;
    if data.is_empty() {
        return Ok(()); // ignore empty lines
    }

    error!("{}", data.strip_suffix("\n").unwrap_or(&data));
    window
        .lock()
        .map_err(|_| anyhow!("Window lock is poisoned"))?
        .emit("process-output", data)?;
    Ok(())
}

fn handle_progress(
    window: &ShareableWindow,
    progress_update: ProgressUpdate,
) -> anyhow::Result<()> {
    window
        .lock()
        .map_err(|_| anyhow!("Window lock is poisoned"))?
        .emit("progress-update", &progress_update)?;

    // Check if progress update is label update
    if let ProgressUpdate::SetLabel(label) = progress_update {
        handle_log(window, &label)?;
    }
    Ok(())
}

fn handle_log(window: &ShareableWindow, msg: &str) -> anyhow::Result<()> {
    info!("{}", msg);

    if let Ok(k) = window.lock() {
        let _ = k.emit("process-output", msg);
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn run_client(
    client: Client,
    options: Options,
    mods: Vec<LoaderMod>,
    window: Window,
    app_handle: tauri::AppHandle,
    app_state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    // A shared mutex for the window object.
    let shareable_window: ShareableWindow = Arc::new(Mutex::new(window));

    let minecraft_account = options
        .start_options
        .minecraft_account
        .ok_or("no account selected")?;
    let (account_name, uuid, token, user_type) = match minecraft_account {
        MinecraftAccount::MsaAccount {
            msa: _,
            xbl: _,
            mca,
            profile,
            ..
        } => (
            profile.name,
            profile.id.to_string(),
            mca.data.access_token,
            "msa".to_string(),
        ),
        MinecraftAccount::LegacyMsaAccount {
            name, uuid, token, ..
        } => (name, uuid.to_string(), token, "msa".to_string()),
        MinecraftAccount::OfflineAccount { name, id, .. } => {
            (name, id.to_string(), "-".to_string(), "legacy".to_string())
        }
    };

    let client_account = options.premium_options.account;
    let skip_advertisement = options.premium_options.skip_advertisement
        && client_account
        .as_ref()
        .is_some_and(|x| x.get_user_information().is_some_and(|u| u.premium));

    // Random XUID
    let xuid = Uuid::new_v4().to_string();

    let runner_instance = &app_state.runner_instance;

    if runner_instance
        .lock()
        .map_err(|e| format!("unable to lock runner instance: {:?}", e))?
        .is_some()
    {
        return Err("client is already running".to_string());
    }

    info!("Preparing CyberClient launch manifest...");
    let launch_manifest = build_launch_manifest();

    let data_directory = if !options.start_options.custom_data_path.is_empty() {
        PathBuf::from(&options.start_options.custom_data_path)
    } else {
        LAUNCHER_DIRECTORY.data_dir().to_path_buf()
    };
    provision_client_jar(&app_handle, &data_directory).await?;

    let (terminator_tx, terminator_rx) = tokio::sync::oneshot::channel();

    *runner_instance
        .lock()
        .map_err(|e| format!("unable to lock runner instance: {:?}", e))? = Some(RunnerInstance {
        terminator: terminator_tx,
    });

    let copy_of_runner_instance = runner_instance.clone();

    let parameters = StartParameter {
        java_distribution: options.start_options.java_distribution,
        jvm_args: options.start_options.jvm_args.unwrap_or_else(|| vec![]),
        memory: options.start_options.memory,
        custom_data_path: if !options.start_options.custom_data_path.is_empty() {
            Some(options.start_options.custom_data_path)
        } else {
            None
        },
        auth_player_name: account_name,
        auth_uuid: uuid,
        auth_access_token: token,
        auth_xuid: xuid,
        clientid: auth::AZURE_CLIENT_ID.to_string(),
        user_type,
        keep_launcher_open: options.launcher_options.keep_launcher_open,
        concurrent_downloads: options.launcher_options.concurrent_downloads,
        client,
        client_account,
        skip_advertisement,
    };

    thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let keep_launcher_open = parameters.keep_launcher_open;

                let launcher_data = LauncherData {
                    on_stdout: handle_stdout,
                    on_stderr: handle_stderr,
                    on_progress: handle_progress,
                    on_log: handle_log,
                    hide_window: |w| w.lock().unwrap().hide().unwrap(),
                    data: Box::new(shareable_window.clone()),
                    terminator: terminator_rx,
                };

                if let Err(e) =
                    prelauncher::launch(launch_manifest, parameters, mods, launcher_data).await
                {
                    if !keep_launcher_open {
                        shareable_window.lock().unwrap().show().unwrap();
                    }

                    let message = format!("An error occured:\n\n{:?}", e);
                    shareable_window
                        .lock()
                        .unwrap()
                        .emit("client-error", ())
                        .unwrap();
                    handle_stderr(&shareable_window, message.as_bytes()).unwrap();
                };

                *copy_of_runner_instance
                    .lock()
                    .map_err(|e| format!("unable to lock runner instance: {:?}", e))
                    .unwrap() = None;
                shareable_window
                    .lock()
                    .unwrap()
                    .emit("client-exited", ())
                    .unwrap()
            });
    });

    Ok(())
}

#[tauri::command]
pub(crate) async fn terminate(app_state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut lck = app_state
        .runner_instance
        .lock()
        .map_err(|e| format!("unable to lock runner instance: {:?}", e))?;

    if let Some(inst) = lck.take() {
        info!("Sending sigterm");
        inst.terminator.send(()).unwrap();
    }
    Ok(())
}
