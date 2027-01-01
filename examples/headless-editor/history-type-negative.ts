// Finite type contrasts: the explicit history capability does not broaden
// the accepted ordinary command envelope.
import type {CommandOperation, SdkLocalHistoryVersion, LocalHistoryDirection} from "solace-sdk";
const unsupported:CommandOperation={kind:"undo"};
const wrongVersion:SdkLocalHistoryVersion="sdk-local-history-v2";
const wrongDirection:LocalHistoryDirection="inverse";
void unsupported;void wrongVersion;void wrongDirection;
