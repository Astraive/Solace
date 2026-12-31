import { SDK_SELECTION_READ_VERSION, observeSelection,
  type SelectionStateReader, type SelectionStateRequest, type SelectionStateReply,
  type SelectionObserver, type SelectionChannelValues, type ChangeStream,
} from "solace-sdk";
const reader: SelectionStateReader = {
  version: SDK_SELECTION_READ_VERSION,
  read(request: SelectionStateRequest): SelectionStateReply {
    return {kind:"read",context:request.context,selection:{kind:"unrequested"},
      activeMarks:[],availability:{undo:false,redo:true}};
  },
};
export function attach(stream:ChangeStream):SelectionObserver {
  const observer=observeSelection(stream,reader);
  const selection=observer.subscribe("selection",(state:SelectionChannelValues["selection"])=>{
    if(state.kind==="known"&&state.value.kind==="mapped-range"){
      const byte:number=state.value.anchor.utf8Byte;
      const affinity:"before"|"after"=state.value.focus.affinity;
      void byte;void affinity;
    }
  });
  const availability=observer.subscribe("availability",state=>{
    if(state.kind==="known"){const undo:boolean=state.value.undo;void undo;}
  });
  selection();availability();
  return observer;
}
