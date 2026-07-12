<script>
    import { createEventDispatcher } from "svelte";

    export let icon;
    export let title;
    export let subtitle;

    const dispatch = createEventDispatcher();
</script>

<button class="button-version" on:click={e => dispatch("click", e)}>
    <img class="icon" src="img/icon/icon-version-{icon}.png" alt={title}>
    <div class="title">{title}</div>
    <div class="subtitle">{subtitle}</div>
</button>

<style>
    .button-version {
        background-color: rgba(0, 0, 0, .26);
        clip-path: polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 10px 100%, 0 calc(100% - 10px));
        text-align: center;
        border: solid 1px transparent;
        padding: 10px;
        transition: ease border-color .2s, ease background-color .2s, ease transform .2s, ease box-shadow .2s;
        cursor: pointer;
    }

    .button-version:hover {
        border-color: #D9C63A;
        background-color: rgba(217, 198, 58, 0.08);
        transform: translateY(-2px);
        box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35);
    }

    .button-version .icon {
        margin-bottom: 5px;
    }

    .button-version .title {
        color: white;
        font-size: 12px;
        letter-spacing: 0.5px;
        margin-bottom: 2px;
    }

    .button-version .subtitle {
        font-size: 10px;
        letter-spacing: 1px;
        text-transform: uppercase;
        color: rgba(255, 255, 255, .5);
    }
</style>