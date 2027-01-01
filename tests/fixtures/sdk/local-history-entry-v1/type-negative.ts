import type { SdkLocalHistoryVersion, LocalHistoryDirection, CommandOperation } from "solace-sdk";
const wrongVersion: SdkLocalHistoryVersion = "sdk-local-history-v2";
const wrongDirection: LocalHistoryDirection = "inverse";
const fakeOrdinaryUndo: CommandOperation = {kind:"undo"};
