<script lang="ts">
    import DefaultLayout from "./domain/layouts/DefaultLayout.svelte";
    import Dialog from "./components/Dialog.svelte"
    import { entries } from "./domain/stores/entries";
    import { settings } from "./domain/stores/settings";
    import Settings from "./domain/Settings.svelte"
    import { checkForUpdates, invokeInit,invokeGetSettings,invokeSetSettings} from "./util/tauri";

    let updateAvailable = $state(false);

    checkForUpdates()
        .then((result) => {
            updateAvailable = result;
        })
        .catch((e) => {
            console.error("Could not check for updates", e);
        });

    let allEntries = entries.loadAll()
    let settingsLoaded = settings.load()
    Promise.all([allEntries, settingsLoaded]).then(() => invokeInit()).catch((e) => console.error("Could not load window", e))
    let settingsDialogOpen = $state(false)
</script>

<main>
    {#await allEntries then}
        <DefaultLayout
            {updateAvailable}
            openSettings={() => settingsDialogOpen = true}
            />
    {:catch e}
        <p class="error">
            Failed to load :-(
        </p>
        <p class="error">
            {e}
        </p>
    {/await}

    <Dialog open={settingsDialogOpen} close={() => {settingsDialogOpen = false}}>
        <Settings />
    </Dialog>
</main>

<!-- svelte-ignore css_unused_selector -->
<style lang="sass" global>
    @font-face
        font-family: Inter
        font-style: normal
        font-weight: 400
        src: url("/assets/Inter-Regular.ttf") format("truetype")

    body
        margin: 0
        font-family: Inter

    main
        height: 100vh
        width: 100vw

    p .error
        color: red
</style>
