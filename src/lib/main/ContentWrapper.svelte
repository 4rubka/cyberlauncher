<script>
    import {fly} from "svelte/transition";
</script>

<div class="wrapper" in:fly={{y: 14, duration: 320, delay: 80}}>
    <div class="scanlines" aria-hidden="true"></div>
    <slot />
</div>

<style>
    .wrapper {
        background: color-mix(in srgb, #0A0906 78%, transparent);
        border: 1px solid rgba(217, 198, 58, 0.3);
        box-shadow: 0 0 26px rgba(0, 0, 0, 0.5), inset 0 0 40px rgba(0, 0, 0, 0.3);
        backdrop-filter: blur(10px);
        /* Angular cyberpunk cut corners, matching the in-game ClickGui frame */
        clip-path: polygon(0 0, calc(100% - 22px) 0, 100% 22px, 100% 100%, 22px 100%, 0 calc(100% - 22px));
        flex: 1;
        position: relative;
        display: flex;
        justify-content: center;
        padding: 40px;
        overflow: hidden;
    }

    /* Faint drifting scanline texture behind the content - cheap way to keep the panel
       feeling "alive" without shipping an actual video background. */
    .scanlines {
        position: absolute;
        inset: 0;
        pointer-events: none;
        opacity: 0.05;
        background-image: repeating-linear-gradient(
            to bottom,
            #D9C63A 0px,
            #D9C63A 1px,
            transparent 1px,
            transparent 3px
        );
        background-size: 100% 3px;
        animation: scan-drift 6s linear infinite;
    }

    @keyframes scan-drift {
        from {
            background-position: 0 0;
        }
        to {
            background-position: 0 300px;
        }
    }
</style>
