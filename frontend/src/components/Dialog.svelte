<script lang="ts">
    import IconButton from "./IconButton.svelte"
    import Close from "./icons/Close.svelte"

    interface Props {
      open: boolean,
      close: () => void
    }

    const { open, close, children } = $props()
</script>

{#if open}
<div class="background">
    <div class="dialog">
        <div class="content">
            {@render children()}
        </div>

        <div class="buttons">
            <IconButton onClick={() => close()} size="small" label="Close dialog">
                <Close/>
            </IconButton>
        </div>
    </div>
</div>
{/if}

<style lang="sass">
    .background
        position: absolute
        top: 0
        left: 0
        bottom: 0
        right: 0
        heigth: 100%
        width: 100%
        background-color: #000000aa
        display: flex
        justify-content: center
        align-items: center

    .dialog
        background-color: #fff
        border-radius: 8px
        padding: 16px

    .content
        padding: 16px

    .buttons
        display: flex
        justify-content: end
</style>
