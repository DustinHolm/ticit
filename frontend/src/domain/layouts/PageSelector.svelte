<script lang="ts">
    import Flex from "../../components/Flex.svelte";
    import IconButton from "../../components/IconButton.svelte";
    import ArrowLeft from "../../components/icons/ArrowLeft.svelte";
    import ArrowRight from "../../components/icons/ArrowRight.svelte";
    import Settings from "../../components/icons/Settings.svelte";
    import DayMark from "../DayMark.svelte";
    import { date, nextDayPossible } from "../stores/date";
    import { dateAsString } from "../../util/time";

    interface Props {
        updateAvailable: boolean;
        onPrevious: () => void;
        previousPossible: boolean;
        onNext: () => void;
        nextPossible: boolean;
        openSettings: () => void
    }

    let { updateAvailable, onPrevious, previousPossible, onNext, nextPossible, openSettings }: Props = $props();
</script>

<Flex padding="8px" alignItems="center">
    <Flex direction="column" justifyContent="flex-end" alignItems="center">
        {#if updateAvailable}
            <a href="https://github.com/DustinHolm/ticit/releases" target="_blank">Update</a>
        {/if}
        <IconButton onClick={onPrevious} disabled={!previousPossible} label="Show previous content" size="small">
            <ArrowLeft />
        </IconButton>
    </Flex>

    <Flex alignItems="center">
        <IconButton onClick={date.previous} label="Previous day">
            <ArrowLeft />
        </IconButton>

        <div class="space"></div>

        <span id="date">{dateAsString($date)}</span>

        <IconButton onClick={openSettings} label="Open Settings" size="small">
            <Settings />
        </IconButton>

        <DayMark/>

        <div class="space"></div>

        <IconButton onClick={date.next} label="Next day" disabled={!$nextDayPossible}>
            <ArrowRight />
        </IconButton>
    </Flex>

    <Flex direction="column" justifyContent="flex-end" alignItems="center">
        <IconButton onClick={onNext} disabled={!nextPossible} label="Show next content" size="small">
            <ArrowRight />
        </IconButton>
    </Flex>
</Flex>

<style lang="sass">
    #date
        text-align: center
        font-size: larger

    .space
        padding: 0 8px
</style>
