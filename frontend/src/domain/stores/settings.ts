import { get, writable } from "svelte/store";
import { invokeGetSettings, invokeSetSettings } from "../../util/tauri";
import { entries } from "./entries";
import type { Settings } from "../../types";

const createSettings = () => {
    const state = writable<Settings>(null as unknown as Settings);

    const load = async () => {
        const settings = await invokeGetSettings();
        state.set(settings);
    };

    const setSetting = <T extends keyof Settings>(key: T, value: Settings[T]) => {
        const settings = get(state);
        if (settings == null) return;
        settings[key] = value;
        state.set(settings);
        invokeSetSettings(settings)
            .then(() => {
                console.log("updated settings", settings);
                entries.loadAll();
            })
            .catch((e) => console.error(e));
    };

    const subscribe = state.subscribe;

    return { subscribe, load, setSetting };
};

export const settings = createSettings();
