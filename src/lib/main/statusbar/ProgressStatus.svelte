<script>
    export let value;
    export let max;
    export let text;
</script>

<div class="wrapper">
    <div class="text">{text}</div>
    <progress class="progress" {value} {max} />
</div>

<style>
    .wrapper {
        position: relative;
    }

    .wrapper,
    .progress {
        width: 100%;
        height: 100%;
    }

    .progress::-webkit-progress-bar {
        background-color: transparent;
    }

    .progress::-webkit-progress-value {
        background-color: #D9C63A;
    }

    .text {
        color: white;
        text-shadow: 0 1px 3px rgba(0, 0, 0, 0.8);
        position: absolute;
        top: 50%;
        max-width: calc(100% - 40px);
        transform: translateY(-50%);
        left: 20px;
        text-overflow: ellipsis;
        overflow: hidden;
        white-space: nowrap;
    }
</style>
