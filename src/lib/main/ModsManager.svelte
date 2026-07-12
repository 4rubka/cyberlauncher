<script>
    import {createEventDispatcher} from "svelte";
    import {invoke} from "@tauri-apps/api/core";
    import {open as dialogOpen} from "@tauri-apps/plugin-dialog";
    import {openPath} from "@tauri-apps/plugin-opener";
    import SettingsContainer from "../settings/SettingsContainer.svelte";
    import SettingWrapper from "../settings/SettingWrapper.svelte";
    import CustomModSetting from "../settings/CustomModSetting.svelte";
    import IconButtonSetting from "../settings/IconButtonSetting.svelte";
    import Description from "../settings/Description.svelte";

    export let branch;
    export let mcVersion;
    export let customMods = [];

    const dispatch = createEventDispatcher();

    let searchQuery = "";
    let searching = false;
    let searchStatus = null; // { ok: boolean, text: string }

    async function deleteMod(event) {
        try {
            await invoke("delete_custom_mod", {
                branch,
                mcVersion,
                modName: `${event.detail.name}.jar`
            });
            dispatch("updateMods");
        } catch (error) {
            console.error("Failed to delete mod:", error);
            alert(`Failed to delete mod: ${error}`);
        }
    }

    async function installMod() {
        try {
            const selected = await dialogOpen({
                directory: false,
                multiple: true,
                filters: [{ name: "", extensions: ["jar"] }],
                title: "Select a Fabric mod to install"
            });

            if (selected) {
                for (const file of selected) {
                    await invoke("install_custom_mod", { branch, mcVersion, path: file });
                }

                dispatch("updateMods");
            }
        } catch (error) {
            console.error("Failed to install mod:", error);
            alert(`Failed to install mod: ${error}`);
        }
    }

    async function openModsFolder() {
        try {
            const path = await invoke("get_custom_mods_path", { branch, mcVersion });
            await openPath(path);
        } catch (error) {
            console.error("Failed to open mods folder:", error);
            alert(`Failed to open mods folder: ${error}`);
        }
    }

    async function installFromModrinth() {
        const query = searchQuery.trim();
        if (!query || searching) return;

        searching = true;
        searchStatus = null;

        try {
            const title = await invoke("search_and_install_mod", { query, branch, mcVersion });
            searchStatus = { ok: true, text: `Installed "${title}".` };
            searchQuery = "";
            dispatch("updateMods");
        } catch (error) {
            searchStatus = { ok: false, text: String(error) };
        } finally {
            searching = false;
        }
    }
</script>

<SettingsContainer
        title="Manage mods"
        on:hideSettings={() => dispatch("hide")}
>
    <Description
            description="CyberClient always loads. Add extra Fabric mods here to run alongside it - they'll be enabled by default on next launch."
    />

    <SettingWrapper title="Install from Modrinth">
        <div class="mod-search">
            <input
                    class="mod-search-input"
                    type="text"
                    placeholder="Mod name, e.g. Sodium"
                    bind:value={searchQuery}
                    on:keydown={(e) => e.key === "Enter" && installFromModrinth()}
            />
            <button class="mod-search-button" disabled={searching || !searchQuery.trim()} on:click={installFromModrinth}>
                {searching ? "Searching..." : "Install"}
            </button>
        </div>
        {#if searchStatus}
            <div class="search-status" class:error={!searchStatus.ok}>{searchStatus.text}</div>
        {/if}
    </SettingWrapper>

    <SettingWrapper title={`Additional mods - Fabric ${mcVersion}`}>
        <div slot="title-element" class="title-actions">
            <IconButtonSetting
                    text="Folder"
                    icon="icon-directory-open"
                    on:click={openModsFolder}
            />
            <IconButtonSetting
                    text="Install"
                    icon="icon-plus"
                    on:click={installMod}
            />
        </div>
        {#each customMods as mod}
            <CustomModSetting
                    title={mod.name}
                    bind:value={mod.enabled}
                    on:delete={deleteMod}
            />
        {/each}
    </SettingWrapper>
</SettingsContainer>

<style>
    .title-actions {
        display: flex;
        gap: 14px;
    }

    .mod-search {
        display: grid;
        grid-template-columns: 1fr max-content;
        gap: 8px;
    }

    .mod-search-input {
        width: 100%;
        background-color: rgba(0, 0, 0, .26);
        border: none;
        border-bottom: solid 1px #D9C63A;
        color: white;
        font-family: "Inter", sans-serif;
        font-size: 13px;
        padding: 8px;
        border-radius: 3px;
    }

    .mod-search-button {
        background-color: #D9C63A;
        color: #050508;
        border: none;
        clip-path: polygon(0 0, calc(100% - 8px) 0, 100% 8px, 100% 100%, 8px 100%, 0 calc(100% - 8px));
        padding: 0 16px;
        font-family: "Inter", sans-serif;
        font-size: 12px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 1px;
        cursor: pointer;
        transition: background-color ease .2s;
    }

    .mod-search-button:hover:not(:disabled) {
        background-color: #FF003C;
        color: #F8F9FA;
    }

    .mod-search-button:disabled {
        opacity: 0.5;
        cursor: default;
    }

    .search-status {
        margin-top: 8px;
        font-size: 11px;
        color: #39FF14;
    }

    .search-status.error {
        color: #FF003C;
    }
</style>
