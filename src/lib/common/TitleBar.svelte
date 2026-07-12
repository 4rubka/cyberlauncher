<div class="title-bar">
    <slot />
</div>

<style>
    .title-bar {
        display: flex;
        justify-content: space-between;
        align-items: center;
        gap: 20px;
        margin-bottom: 24px;
        padding-bottom: 16px;
        border-bottom: 1px solid rgba(217, 198, 58, 0.2);
    }
</style>