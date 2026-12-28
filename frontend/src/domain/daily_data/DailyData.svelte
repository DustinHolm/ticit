<script lang="ts">
    import Flex from "../../components/Flex.svelte";
    import { breakEntry, totalTime, weeklyTotalTime } from "../stores/summaries";
    import { secondsAsDurationString } from "../../util/time";

    let breakDuration = $derived($breakEntry.then((entry) => (entry ? entry.duration : 0)));
</script>

{#await Promise.all([$totalTime, breakDuration, $weeklyTotalTime])}
    <Flex padding="8px">
        <div>
            <span>Time worked: {secondsAsDurationString(0, false)}</span>
            <span>Break time: {secondsAsDurationString(0, false)}</span>
        </div>

        <span>Total time Week: {secondsAsDurationString(0, false)}</span>
    </Flex>
{:then resolved}
    <Flex padding="8px">
        <span>
            Work: {secondsAsDurationString(resolved[0], false)}
            (Break: {secondsAsDurationString(resolved[1], false)})
        </span>

        <span>Total work this week: {secondsAsDurationString(resolved[2], false)}</span>
    </Flex>
{/await}
