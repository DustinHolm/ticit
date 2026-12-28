<script lang="ts">
    import IconButton from "../components/IconButton.svelte"
    import Home from "../components/icons/Home.svelte"
    import Office from "../components/icons/Office.svelte"
    import { invokeGetDayMark, invokeSetDayMark } from "../util/tauri";
    import {settings} from "./stores/settings"
    import { date } from "./stores/date";

    let key = $state(0)
</script>

{#key key}
{#await invokeGetDayMark($date)}
    <IconButton disabled={true} size="small">
        {#if $settings.default_mobile}
            <Office />
        {:else}
            <Home />
        {/if}
    </IconButton>
{:then isMarked}
    <IconButton
        label={$settings.default_mobile ? "Mark as office day" : "Mark as mobile day"}
        size="small"
        color={isMarked ? "white" : undefined}
        background={isMarked ? "lightblue" : undefined}
        onClick={() => void invokeSetDayMark($date, !isMarked).then(()=> key = Math.random())}
    >
        {#if $settings.default_mobile}
            <Office />
        {:else}
            <Home />
        {/if}
    </IconButton>
{/await}
{/key}
