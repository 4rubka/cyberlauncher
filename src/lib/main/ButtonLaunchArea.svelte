<script>
    import { createEventDispatcher } from "svelte";


    export let text;
    export let active;
    export let pulse = false;

    const dispatch = createEventDispatcher();
</script>

<button class="button" class:active class:pulse type="button" on:click={e => dispatch("click", e)}>{text}</button>

<style>
    .button {
        background: unset;
        border: none;
        background-color: #D9C63A;
        color: #050508;
        font-size: 14px;
        border-radius: 3px;
        clip-path: polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 14px 100%, 0 calc(100% - 14px));
        text-transform: uppercase;
        letter-spacing: 2px;
        display: block;
        padding: 16px;
        transition: background-color ease .2s;
        font-family: "Inter", sans-serif;
        cursor: pointer;
        width: 100%;
        font-weight: 600;
    }

    .button:hover {
        background-color: #FF003C;
        color: #F8F9FA;
    }

    .button.active {
        background-color: #FF003C;
        color: #F8F9FA;
    }

    .button.active:hover {
        background-color: #D00032;
    }

    /* Slow breathing glow on the primary call-to-action, so it reads as "alive" rather
       than a flat static button. */
    .button.pulse {
        animation: launch-pulse 2.4s ease-in-out infinite;
    }

    .button.pulse:hover {
        animation: none;
    }

    @keyframes launch-pulse {
        0%, 100% {
            box-shadow: 0 0 0 rgba(217, 198, 58, 0);
        }
        50% {
            box-shadow: 0 0 22px rgba(217, 198, 58, 0.55);
        }
    }
</style>