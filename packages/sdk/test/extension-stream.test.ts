import { expect, test } from "bun:test";
import {
  SDK_SESSION_CONTRACT, SDK_EXTENSION_CONTRACT, SDK_COMPACT_DELIVERY_VERSION,
  registerExtensions, openRegisteredSession, invokeRegisteredCommand, attachChanges,
  type ExtensionBindingCapabilities, type ExtensionManifest,
  type BindingFactory, type BindingContext, type BindingDelivery, type BindingOperation,
  type CommandBatch, type BindingCommandReply, type ProjectionSnapshot, type CompactDeliveryV1,
  type ChangeNotification,
} from "../src/index.ts";

test("public registered command installs one matching recorded stream delta through the checked authority", async () => {
  const initial: BindingContext = Object.freeze({ documentId:"doc-extension-stream", lineageId:"recorded-lineage", revision:"r0" });
  const next = Object.freeze({ ...initial, revision:"r1" });
  const group = {id:"G1",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:["P1"]} as const;
  const paragraph = {id:"P1",type:"paragraph",headingLevel:0,text:"ink",markRuns:[],properties:[],childIds:[]} as const;
  const untouched = {...paragraph,id:"Q",text:"unchanged"} as const;
  const seed: ProjectionSnapshot = {rootChildIds:["G1","Q"],blocks:[group,paragraph,untouched]};
  const changed: BindingCommandReply = {kind:"changed",context:next,baseRevision:initial.revision,changes:{
    rootListChanged:false,affectedIds:["G3","G1","P3"],selection:{kind:"unrequested"},records:[
      {kind:"Insert",id:"G3",parent:"G1",index:1,block:{type:"group",headingLevel:0,text:"",markRuns:[]}},
      {kind:"Insert",id:"P3",parent:"G3",index:0,block:{type:"paragraph",headingLevel:0,text:"solar ink",markRuns:[]}},
    ],
  }};
  const delivery: BindingDelivery<CompactDeliveryV1> = {context:next,value:{
    version:SDK_COMPACT_DELIVERY_VERSION,baseRevision:initial.revision,changes:changed.changes,
  }};
  let listener: ((event:BindingDelivery<CompactDeliveryV1>)=>void)|undefined;
  let opens=0,captures=0,proposals=0,detaches=0,releases=0;
  const calls: BindingOperation<CommandBatch>[] = [];
  const factory: BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> = {
    contract:SDK_SESSION_CONTRACT, profile:"recording-extension-stream-v1",
    open() {
      opens++;
      return {
        identity:initial,
        capture(){captures++;return {context:initial,value:seed};},
        invoke(operation){calls.push(operation);listener?.(delivery);return changed;},
        subscribe(receive){listener=receive;return ()=>{detaches++;listener=undefined;};},
        release(){releases++;},
      };
    },
  };
  const scope = {
    bindingProfile:factory.profile,
    schema:{id:"solace.review-core",version:1,validationProfile:"core-validation-v1",segmentationProfile:"uax29-17.0.0-default-egc"},
    portable:{format:"solace.document",formatVersion:1,encoding:"utf8-json"},requiredFeatures:[],optionalFeatures:[],
  } as const;
  const capabilities: ExtensionBindingCapabilities = {scope,blocks:["group","paragraph"],
    operations:["insert"],codecDirections:[],presentation:[]};
  const meta = {api:{major:1,minimumMinor:0,maximumMinor:0},revision:1,
    origin:{kind:"custom",maintainer:"original recording fixture",sourceSha256:"a".repeat(64)},
    compatibility:scope,renderers:[],codecs:[]} as const;
  const first: ExtensionManifest = {...meta,id:"fixture.structure",blocks:[{id:"fixture.structure.group",blockType:"group"}],
    commands:[{id:"fixture.structure.insert",operations:["insert"],propose(context,intent){
      expect(context).toEqual(initial);expect(intent).toBe("nest");proposals++;
      return {operations:[
        {kind:"insert",parent:{kind:"block",id:"G1"},index:1,id:"G3",block:{type:"group"}},
        {kind:"insert",parent:{kind:"block",id:"G3"},index:0,id:"P3",block:{type:"paragraph",text:"solar ink",markRuns:[]}},
      ],selection:{kind:"unrequested"},history:{kind:"command"}};
    }}]};
  const second: ExtensionManifest = {...meta,id:"fixture.text",blocks:[{id:"fixture.text.paragraph",blockType:"paragraph"}],commands:[]};
  const admission=registerExtensions(factory,capabilities,[first,second]);
  if(admission.kind!=="registered")throw Error("recording registration refused");
  expect(admission.registry.contract).toBe(SDK_EXTENSION_CONTRACT);
  expect(admission.registry.extensions.map(e=>e.id)).toEqual(["fixture.structure","fixture.text"]);
  expect(opens).toBe(0);
  const session=await openRegisteredSession(admission.registry,{kind:"open",documentId:initial.documentId,input:null});
  const stream=await attachChanges(session);
  const observed: ChangeNotification[]=[];
  const unsubscribe=stream.subscribe(event=>{observed.push(event);});
  const before=stream.view!;
  const priorQ=before.blocks.find(row=>row.id==="Q");
  const actual=await invokeRegisteredCommand(admission.registry,session,"fixture.structure.insert",initial,"nest");
  expect(actual.kind).toBe("changed");
  expect(session.state).toBe("ready");
  expect(session.lastAdmittedContext).toEqual(next);
  expect(stream.context).toEqual(next);
  expect(stream.view).toEqual({rootChildIds:["G1","Q"],blocks:[
    {...group,childIds:["P1","G3"]},paragraph,
    {id:"G3",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:["P3"]},
    {id:"P3",type:"paragraph",headingLevel:0,text:"solar ink",markRuns:[],properties:[],childIds:[]},
    untouched,
  ]});
  expect(stream.view!.blocks.find(row=>row.id==="Q")).toBe(priorQ);
  expect(before).toEqual(seed);
  expect(observed.map(x=>x.kind)).toEqual(["snapshot","delta"]);
  const delta=observed[1];
  if(delta?.kind!=="delta")throw Error("recording delta missing");
  expect(delta.context).toEqual(next);expect(delta.baseRevision).toBe(initial.revision);
  expect(delta.affectedIds).toEqual(["G3","G1","P3"]);
  listener?.(delivery);
  expect(observed).toHaveLength(2);
  expect(await invokeRegisteredCommand(admission.registry,session,"fixture.structure.insert",initial,"nest"))
    .toEqual({kind:"extension-refused",reason:"wrong-revision"});
  expect({opens,captures,proposals,invokes:calls.length}).toEqual({opens:1,captures:1,proposals:1,invokes:1});
  expect(calls[0]!.context).toEqual(initial);
  unsubscribe();await session.dispose();await session.dispose();
  expect({detaches,releases}).toEqual({detaches:1,releases:1});
});
