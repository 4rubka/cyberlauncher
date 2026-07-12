<script>
    import { createEventDispatcher } from "svelte";
    import ButtonLaunchArea from "./ButtonLaunchArea.svelte";
    import ButtonVersion from "./ButtonVersion.svelte";

    export let versionInfo;
    export let mcVersion;
    export let lbVersion;
    export let running;

    const dispatch = createEventDispatcher();
</script>

<div class="launch-area">
    <div class="banner">
        <div class="banner-media" style="background-image: url({versionInfo.bannerUrl});"></div>
        <div class="banner-shade"></div>
        <div class="title">{versionInfo.title}</div>
        <div class="date">{versionInfo.date}</div>
    </div>

    <div class="version-selector">
        <ButtonVersion icon="lb" title="v{lbVersion}" subtitle="CyberClient" on:click={() => dispatch("showModsManager")} />
        <ButtonVersion icon="mc" title={mcVersion} subtitle="Manage Mods" on:click={() => dispatch("showModsManager")} />
    </div>

    {#if running}
        <div class="running-button-wrapper">
            <ButtonLaunchArea text="Terminate" active={true} on:click={() => dispatch("terminate")} />
            <ButtonLaunchArea text="Log" active={false} on:click={() => dispatch("showClientLog")} />
        </div>
    {:else}
        <ButtonLaunchArea text="Launch CyberClient" active={false} pulse={true} on:click={() => dispatch("launch")} />
    {/if}
</div>

<style>
    .launch-area {
        flex-direction: column;
        display: flex;
        row-gap: 24px;
        width: 100%;
        max-width: 620px;
        max-height: 100%;
        margin: auto;
        overflow: hidden;
    }

    .banner {
        border: 1px solid rgba(217, 198, 58, 0.3);
        clip-path: polygon(0 0, calc(100% - 20px) 0, 100% 20px, 100% 100%, 20px 100%, 0 calc(100% - 20px));
        height: 220px;
        overflow: hidden;
        position: relative;
        display: flex;
        align-items: flex-end;
    }

    /* Slow Ken Burns drift on the banner art - gives the launch screen a bit of
       "alive" motion without needing an actual video asset. */
    .banner-media {
        position: absolute;
        inset: 0;
        background-size: cover;
        background-position: center;
        animation: banner-kenburns 16s ease-in-out infinite alternate;
    }

    @keyframes banner-kenburns {
        from {
            transform: scale(1) translate(0, 0);
        }
        to {
            transform: scale(1.12) translate(-1.5%, -1.5%);
        }
    }

    .banner-shade {
        position: absolute;
        inset: 0;
        background: linear-gradient(to bottom, transparent, #050508cc);
    }

    .banner .title {
        position: relative;
        font-weight: 800;
        letter-spacing: 1.5px;
        text-transform: uppercase;
        color: #D9C63A;
        text-shadow: 0 0 12px rgba(217, 198, 58, 0.5);
        font-size: 26px;
        margin: 16px 24px;
    }

    .banner .date {
        font-size: 10px;
        letter-spacing: 1.5px;
        text-transform: uppercase;
        padding: 5px 10px;
        background-color: rgba(0, 0, 0, .6);
        color: #FF003C;
        position: absolute;
        top: 12px;
        right: 12px;
    }

    .version-selector {
        display: grid;
        grid-template-columns: 1fr 1fr;
        column-gap: 12px;
    }

    .running-button-wrapper {
        display: grid;
        grid-template-columns: 1fr max-content;
        column-gap: 10px;
    }
</style>
