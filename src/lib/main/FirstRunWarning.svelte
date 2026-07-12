<script>
    import {createEventDispatcher} from "svelte";
    import SettingsContainer from "../settings/SettingsContainer.svelte";
    import Description from "../settings/Description.svelte";
    import ButtonSetting from "../settings/ButtonSetting.svelte";

    const dispatch = createEventDispatcher();
</script>

<SettingsContainer
        title="Welcome to CyberClient!"
        on:hideSettings={() => dispatch('hide')}
>
    <Description
            description="During the first launch or when a new client update is available, a download window will show up. Once the download finishes, CyberClient will start automatically. Welcome to Night City, choom."
    />

    <ButtonSetting
            text="Continue"
            on:click={() => dispatch('continue')}
            color="#D9C63A"
    />
</SettingsContainer>