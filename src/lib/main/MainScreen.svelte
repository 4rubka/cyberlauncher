<!-- lib/main/MainScreen.svelte -->
<script>
    import {invoke} from "@tauri-apps/api/core";
    import {listen} from "@tauri-apps/api/event";
    import VerticalFlexWrapper from "../common/VerticalFlexWrapper.svelte";
    import MainHeader from "./MainHeader.svelte";
    import ContentWrapper from "./ContentWrapper.svelte";
    import LaunchArea from "./LaunchArea.svelte";
    import ClientLog from "./log/ClientLog.svelte";
    import Settings from "./settings/Settings.svelte";
    import ModsManager from "./ModsManager.svelte";
    import FirstRunWarning from "./FirstRunWarning.svelte";
    import {onMount} from "svelte";

    export let client;
    export let options;

    // CyberClient ships as a single fixed build - there is no branch/build catalog to
    // pull from an API. This mirrors the constants the launcher backend hardcodes in
    // src-tauri/src/app/gui/commands/client.rs.
    const CYBERCLIENT_BRANCH = "cyberclient";
    const CYBERCLIENT_LB_VERSION = "1.0.0";
    const CYBERCLIENT_MC_VERSION = "26.1.2";

    let running = false;

    let logShown = false;
    let settingsShown = false;
    let modsManagerShown = false;
    let firstRunWarningShown = false;
    let log = [];

    let customMods = [];

    const versionInfo = {
        bannerUrl: "img/banner.png",
        title: `CyberClient v${CYBERCLIENT_LB_VERSION}`,
        date: "Edgerunners Edition"
    };

    async function updateMods() {
        customMods = await invoke("get_custom_mods", {
            branch: CYBERCLIENT_BRANCH,
            mcVersion: CYBERCLIENT_MC_VERSION
        });
    }

    async function runClient() {
        if (options.launcher.firstRun) {
            firstRunWarningShown = true;
            return;
        }

        if (running) return;

        log = [];

        try {
            running = true;
            progressState = { max: 0, value: 0, text: "Starting client..." };

            await authenticate();
            await checkMemory();
            await launchClient();
        } catch (error) {
            console.error("Failed to start client:", error);
            log = [...log, `Failed to start client: ${error}`];
            running = false;
            logShown = true;
        }
    }

    let progressState = {
        max: 0,
        value: 0,
        text: ""
    };

    const WARNING_MEMORY = 4096;

    async function authenticate() {
        progressState.text = "Refreshing minecraft session...";
        try {
            options.start.account = await invoke("refresh", {
                client,
                accountData: options.start.account
            });
        } catch (e) {
            options.start.account = null;
            throw e;
        }
    }

    async function checkMemory() {
        if (options.start.memory < WARNING_MEMORY) {
            const confirmed = await confirm(
                `You are about to launch the client with less than ${WARNING_MEMORY} MB of memory. This may cause performance issues. Do you want to continue?`
            );

            if (!confirmed) {
                running = false;
                throw new Error("Memory warning declined");
            }
        }
    }

    async function launchClient() {
        await options.store();
        await invoke("run_client", {
            client,
            options,
            mods: customMods.filter(mod => mod.enabled)
        });
    }

    async function terminateClient() {
        await invoke("terminate");
    }

    async function continueAfterFirstRun() {
        await hideFirstRunWarning();
        await runClient();
    }

    async function hideFirstRunWarning() {
        firstRunWarningShown = false;
        if (options.launcher.firstRun) {
            options.launcher.firstRun = false;
            await options.store();
        }
    }

    listen("process-output", (event) => {
        log = [...log, event.payload];
    });

    listen("progress-update", (event) => {
        const { type, value } = event.payload;
        switch (type) {
            case "max":
                progressState.max = value;
                break;
            case "progress":
                progressState.value = value;
                break;
            case "label":
                progressState.text = value;
                break;
        }
    });

    listen("client-exited", () => {
        running = false;
    });

    listen("client-error", () => {
        logShown = true;
    });

    onMount(updateMods);
</script>

{#if firstRunWarningShown}
    <FirstRunWarning
            on:hide={hideFirstRunWarning}
            on:continue={continueAfterFirstRun}
    />
{/if}

{#if logShown}
    <ClientLog messages={log} on:hideClientLog={() => logShown = false} />
{/if}

{#if settingsShown}
    <Settings
            {client}
            bind:options
            on:hide={async () => {
                settingsShown = false;
                await options.store();
            }}
    />
{/if}

{#if modsManagerShown}
    <ModsManager
            branch={CYBERCLIENT_BRANCH}
            mcVersion={CYBERCLIENT_MC_VERSION}
            {customMods}
            on:updateMods={updateMods}
            on:hide={() => modsManagerShown = false}
    />
{/if}

<VerticalFlexWrapper
        blur={settingsShown || modsManagerShown || logShown || firstRunWarningShown}
>
    <MainHeader
            account={options.start.account}
            {running}
            {progressState}
            on:showSettings={() => settingsShown = true}
    />

    <ContentWrapper>
        <LaunchArea
                {versionInfo}
                mcVersion={CYBERCLIENT_MC_VERSION}
                lbVersion={CYBERCLIENT_LB_VERSION}
                {running}
                on:showModsManager={() => modsManagerShown = true}
                on:showClientLog={() => logShown = true}
                on:launch={runClient}
                on:terminate={terminateClient}
        />
    </ContentWrapper>
</VerticalFlexWrapper>
