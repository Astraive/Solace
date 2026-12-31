import { SDK_SELECTION_READ_VERSION, type SelectionStateReader, type SelectionObserver } from "solace-sdk";
const wrong:typeof SDK_SELECTION_READ_VERSION="sdk-selection-read-v2";
const badReader:SelectionStateReader={version:"sdk-selection-read-v2",read(){throw Error("not run");}};
declare const observer:SelectionObserver;
observer.subscribe("history",()=>{});
void wrong;void badReader;
