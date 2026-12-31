import { createDocumentIO, SDK_DOCUMENT_IO_VERSION, DocumentIOError, PortableImportRefusal,
  type DocumentIO, type DocumentIOAuthority, type BindingContext, type ChangeStream,
  type PortableTarget, type PortableImportRequest, type PortableExportRequest,
  type PortableAssessment, type PendingPortableImport, type CaptureSnapshotResult,
  type ExportPortableResult, type PreviewPortableResult, type AcceptPortableResult, type CancelPortableResult,
} from "solace-sdk";
declare const authority: DocumentIOAuthority;
declare const stream: ChangeStream;
declare const context: BindingContext;
const io: DocumentIO = createDocumentIO(authority);
const exactVersion: typeof SDK_DOCUMENT_IO_VERSION = io.version;
const target: PortableTarget = {format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const exportRequest: PortableExportRequest = {context,target};
const importRequest: PortableImportRequest = {documentId:context.documentId,target,bytes:new Uint8Array([1])};
const capture: CaptureSnapshotResult = await io.captureSnapshot(stream,context);
const exported: ExportPortableResult = await io.exportPortable(stream,exportRequest);
const preview: PreviewPortableResult = await io.previewImport(importRequest);
if (preview.kind==="pending") {
  const token: PendingPortableImport=preview.pending;
  const assessment: PortableAssessment=preview.report.assessment;
  const accepted: AcceptPortableResult=await io.acceptImport(token);
  const canceled: CancelPortableResult=await io.cancelImport(token);
}
new DocumentIOError("unsupported-authority");
new PortableImportRefusal({code:"portable-rejected"});
