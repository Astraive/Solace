// Actual installed package resolution contrast; no fallback and no initialization.
const rows=[];
for(const spec of ["ai","@ai-sdk/react","@json-render/core","@json-render/react"]){
  let denied;
  try{await import(spec)}catch(e){denied={specifier:spec,code:e.code}}
  if(!denied||!["ERR_MODULE_NOT_FOUND","MODULE_NOT_FOUND"].includes(denied.code))throw Error("Unexpected optional package resolution");
  rows.push(denied);
}
console.log(JSON.stringify(rows));
