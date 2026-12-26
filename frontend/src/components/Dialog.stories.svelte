<script module lang="ts">
    import { defineMeta } from "@storybook/addon-svelte-csf";
    import Dialog from "./Dialog.svelte";

    const { Story } = defineMeta({
        title: "Components/Dialog",
        component: Dialog,
    });
</script>

<Story name="Default" asChild>
    <div>
        I am the Background!

        <Dialog open={true} close={() => console.log("close")}>
            Hello World!
        </Dialog>
    </div>
</Story>

<Story name="State" asChild>
    {let open = $state(false)}
    <div>
        <p>
            I am the Background!
        </p>

        <button onclick={() => {open = true}}>Open</button>

        <Dialog open={open} close={() => {open = false}}>
            Hello World!
        </Dialog>
    </div>
</Story>

<style lang="sass">
    div
        color: green
</style>
