<script>
    import { fly } from "svelte/transition";
    import { createEventDispatcher } from "svelte";

    export let title;

    const dispatch = createEventDispatcher();

    function handleHideClick(e) {
        dispatch("hideSettings");
    }
</script>

<div class="container" in:fly={{ y: -10, duration: 200 }} out:fly={{ y: -10, duration: 200 }}>
    <div class="header">
        <div class="title">{title}</div>
        <button class="button-hide" on:click={handleHideClick}>
            <img class="icon" src="img/icon/icon-button-close.svg" alt="hide">
        </button>
    </div>

    <slot name="tabs" />

    <div class="settings">
        <slot />
    </div>
</div>

<style>
    .container {
        width: 500px;
        position: fixed;
        top: 50%;
        left: 50%;
        transform: translate(-50%, -50%);
        background: color-mix(in srgb, #0A0906 88%, transparent);
        border: 1px solid rgba(217, 198, 58, 0.3);
        backdrop-filter: blur(10px);
        padding: 25px;
        /* Angular cyberpunk cut corners, matching the in-game ClickGui frame */
        clip-path: polygon(0 0, calc(100% - 16px) 0, 100% 16px, 100% 100%, 16px 100%, 0 calc(100% - 16px));
        z-index: 1000;
        max-height: calc(100% - 100px);
        overflow: hidden;
        display: flex;
        flex-direction: column;
        box-shadow: 0 0 22px rgba(0, 0, 0, 0.55);
    }

    .header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: 20px;
        padding-bottom: 12px;
        border-bottom: 1px solid rgba(217, 198, 58, 0.2);
    }

    .title {
        font-size: 15px;
        font-weight: 800;
        letter-spacing: 1.5px;
        text-transform: uppercase;
        color: #D9C63A;
        text-shadow: 0 0 10px rgba(217, 198, 58, 0.3);
    }

    .button-hide {
        background-color: transparent;
        border: none;
        cursor: pointer;
    }

    .settings {
        background-color: rgba(0, 0, 0, 0.26);
        padding: 10px;
        border-radius: 6px;
        display: flex;
        flex-direction: column;
        row-gap: 20px;
        flex: 1;
        overflow: auto;
    }
</style>