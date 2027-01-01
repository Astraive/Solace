const rows = [];
for (const spec of ["solace-ui","solace-ui/unknown","solace-ui/src/Button.tsx","solace-ui/dist/buttons/buttons.js","solace-ui/dist/toolbar/Toolbar.js","solace-ui/unknown.css","solace-ui/src/Tooltip.tsx","solace-ui/dist/tooltip/Tooltip.js","solace-ui/src/Menu.tsx","solace-ui/dist/menu/Menu.js","solace-ui/dist/menu/MenuItem.js"]) {
  try { await import(spec); rows.push({spec,refused:false}); }
  catch (e) { rows.push({spec,refused:true,code:typeof e.code==="string"?e.code:null}); }
}
console.log(JSON.stringify(rows));
