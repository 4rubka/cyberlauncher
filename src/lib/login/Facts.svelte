<script>
    import {fly} from "svelte/transition";

    const facts = [
        {
            title: "Welcome to Night City",
            description: "CyberClient — Cyberpunk Edgerunners edition. Neon-soaked visuals, razor-sharp performance.",
        },
        {
            title: "Blatant or Closet - You Decide!",
            description: "CyberClient comes with many built-in blatant and closet features, making it the perfect all-in-one client.",
        },
        {
            title: "Multi-Version Support",
            description: "With the integrated version changer, you can easily switch between different Minecraft versions without restarting the game!",
        },
        {
            title: "Multi-Server Support",
            description: "CyberClient provides features and bypasses for many different servers."
        },
        {
            title: "Auto Config System",
            description: "The Auto Config System will automatically apply the best settings for you when joining a well-known server.",
        },
        {
            title: "Fully Customizable",
            description: "CyberClient's UI is fully customizable — including this Edgerunners theme. Swap the entire UI to your liking.",
        },
        {
            title: "ScriptAPI",
            description: "The Script API allows you to write your own modules and commands.",
        },
    ];

    let currentFact = 0;

    function handlePrevClick(e) {
        if (currentFact <= 0) {
            currentFact = facts.length - 1;
        } else {
            currentFact--;
        }
    }

    function handleNextClick(e) {
        if (currentFact >= facts.length - 1) {
            currentFact = 0;
        } else {
            currentFact++;
        }
    }

    setInterval(() => {
        handleNextClick();
    }, 5000);
</script>

<div class="wrapper">
    {#key currentFact}
        <div class="fact" in:fly={{duration: 200, x: 50}} out:fly={{duration: 200, x: -50}}>
            <div class="title">{facts[currentFact].title}</div>
            <div class="description">{facts[currentFact].description}</div>
            <div class="buttons-wrapper">
                <button
                    type="button"
                    class="button-switch-fact"
                    on:click={handlePrevClick}
                >
                    <img src="img/icon/icon-prev.svg" alt="prev" />
                </button>
                <button
                    type="button"
                    class="button-switch-fact"
                    on:click={handleNextClick}
                >
                    <img src="img/icon/icon-next.svg" alt="next" />
                </button>
            </div>
        </div>
    {/key}
</div>

<style>
    .wrapper {
        position: relative;
    }

    .fact {
        position: absolute;
        top: 50%;
        left: 50%;
        transform: translate(-50%, -50%);
        width: 400px;
        display: flex;
        flex-direction: column;
        row-gap: 10px;
    }

    .title {
        font-size: 40px;
        color: #D9C63A;
        font-weight: 600;
        text-shadow: 0 0 18px rgba(217, 198, 58, 0.35);
    }

    .description {
        font-size: 18px;
        color: rgba(255, 255, 255, 0.5);
    }

    .buttons-wrapper {
        display: flex;
        column-gap: 10px;
    }

    .button-switch-fact {
        height: 44px;
        width: 44px;
        border-radius: 50%;
        border: solid 2px rgba(255, 255, 255, 0.5);
        background-color: transparent;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: ease background-color 0.2s;
        cursor: pointer;
    }

    .button-switch-fact:hover {
        background-color: rgba(255, 255, 255, 0.1);
    }
</style>
