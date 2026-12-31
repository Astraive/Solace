import { render, type SvgRenderOptions } from "solace-icons/undo";
const hidden: SvgRenderOptions = { mode: "decorative", size: 16 };
const visible: SvgRenderOptions = { mode: "meaningful", size: 24, label: "History <before> & draft" };
const button = document.createElement("button");
button.id = "undo-control"; button.type = "button"; button.setAttribute("aria-label", "Undo last local draft edit");
button.appendChild(render(document, hidden));
const graphic = document.createElement("div"); graphic.id = "undo-graphic";
graphic.appendChild(render(document, visible));
document.body.append(button, graphic);
