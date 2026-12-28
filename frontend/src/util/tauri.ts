import { invoke } from "@tauri-apps/api/core";
import {
    dateAsIsoString,
    dateTimeAsString,
    dateTimeFromString,
    dateWithTime,
    parseSimpleTime,
} from "./time";
import type {
    DailySummary,
    ExistingEntry,
    NewEntry,
    SimpleTime,
    TauriDailySummary,
    TauriExistingEntry,
    TauriNewEntry,
    TauriSimpleTime,
    Settings,
} from "../types";
import { check } from "@tauri-apps/plugin-updater";

export const invokeInit = async () => {
    await invoke("init");
};

export const invokeGetAllEntries = async (currentDate: Date): Promise<ExistingEntry[]> => {
    const tauriEntries: TauriExistingEntry[] = await invoke("all_entries_for_day", {
        day: dateAsIsoString(currentDate),
    });

    return tauriEntries.map(parseExistingEntry);
};

export const invokePutNewEntry = (entry: NewEntry, date: Date): Promise<void> =>
    invoke("new_entry", { entry: formatNewEntry(entry, date) });

export const invokePostExistingEntry = (entry: ExistingEntry, date: Date): Promise<void> =>
    invoke("edit_entry", { entry: formatExistingEntry(entry, date) });

export const invokeDeleteExistingEntry = (entry: ExistingEntry, date: Date): Promise<void> =>
    invoke("delete_entry", { entry: formatExistingEntry(entry, date) });

export const invokePutBreak = (date: Date, time: Date): Promise<void> =>
    invoke("take_break", { time: dateTimeAsString(dateWithTime(date, time)) });

const formatExistingEntry = (entry: ExistingEntry, date: Date): TauriExistingEntry => {
    return {
        id: entry.id,
        name: entry.name,
        description: entry.description,
        time: dateTimeAsString(dateWithTime(date, entry.time)),
        entry_type: entry.entryType,
    };
};

const formatNewEntry = (entry: NewEntry, date: Date): TauriNewEntry => {
    return {
        name: entry.name,
        description: entry.description,
        time: dateTimeAsString(dateWithTime(date, entry.time)),
        entry_type: entry.entryType,
    };
};

const parseExistingEntry = (entry: TauriExistingEntry): ExistingEntry => {
    return {
        id: entry.id,
        name: entry.name,
        description: entry.description,
        time: dateTimeFromString(entry.time),
        entryType: entry.entry_type,
    };
};

export const invokeGetAllDailySummaries = async (date: Date): Promise<DailySummary[]> => {
    const summaries: TauriDailySummary[] = await invoke("durations_for_day", {
        day: dateAsIsoString(date),
    });

    return summaries.map((summary) => ({
        ...summary,
        dailySummaryType: summary.daily_summary_type,
        duration: Number.parseFloat(summary.duration),
    }));
};

export const invokeSimpleTimeForDay = async (date: Date): Promise<SimpleTime> => {
    const simpleTime: TauriSimpleTime = await invoke("simple_time_for_day", {
        day: dateAsIsoString(date),
    });
    return parseSimpleTime(simpleTime);
};

export const invokeTotalSumPerWeek = async (date: Date): Promise<number> => {
    return await invoke("total_work_in_week", { day: dateAsIsoString(date) });
};

export const invokeCompletions = async (): Promise<string[]> => {
    return await invoke("completions");
};

export const invokeGetSettings = async (): Promise<Settings> => {
    return await invoke("get_settings");
};

export const invokeSetSettings = async (settings: Settings): Promise<void> => {
    return await invoke("update_settings", { settings });
};

export const invokeGetDayMark = async (day: Date): Promise<boolean | undefined> => {
    return await invoke("get_day_mark", { day: dateAsIsoString(day) });
};

export const invokeSetDayMark = async (day: Date, value: boolean): Promise<void> => {
    return await invoke("mark_day", { state: value, day: dateAsIsoString(day) });
};

export const checkForUpdates = async (): Promise<boolean> => {
    const result = await check();

    return result !== null;
};
