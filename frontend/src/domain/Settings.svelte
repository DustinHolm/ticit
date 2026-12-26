<script lang="ts">
    import {settings} from "./stores/settings"
    import {type Settings} from "../types"
    import Flex from "../components/Flex.svelte"
</script>

<Flex direction="column">
    <div>
        <label for="mobile">Default to mobile work? <span>(Only affects UI)</span></label>
        <input type="checkbox" id="mobile" checked={$settings.default_mobile}
                onchange={() => settings.setSetting("default_mobile", !$settings.default_mobile)}/>
    </div>

    <div>
        <label for="smooth">Round to quarter-hours?</label>
        <select id="smooth" value={$settings.smoothing} onchange={(e) => settings.setSetting("smoothing", e.currentTarget.value as unknown as Settings["smoothing"])}>
               <option value={"None"}>No</option>
               <option value={"KeepAll"}>Yes, keeping all entries</option>
        </select>
    </div>
</Flex>

<style lang="sass">
    div
        display: flex
        align-items: center
        justify-content: space-between
        padding-top: 8px

    span
        color: grey
        font-style: italic

    label
        margin-right: 8px
</style>
