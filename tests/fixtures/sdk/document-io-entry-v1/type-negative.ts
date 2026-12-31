import { createDocumentIO, type DocumentIOAuthority, type DocumentIO, type PortableTarget } from "solace-sdk";
declare const authority: DocumentIOAuthority;
declare const io: DocumentIO;
createDocumentIO({...authority,version:"sdk-document-io-v2"});
const target: PortableTarget = {format:"solace.document",formatVersion:2,encoding:"utf8-json"};
io.acceptImport({});
