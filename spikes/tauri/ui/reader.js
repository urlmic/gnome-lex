"use strict";
const invoke = window.__TAURI__.core.invoke;
const byId = id => document.getElementById(id);
let current, busy = false;
const history = [];
function button(label, action) {
  const b = document.createElement("button");
  b.textContent = label;
  b.addEventListener("click", action);
  return b;
}
async function run(action) {
  if (busy) return;
  busy = true;
  byId("status").textContent = "";
  try { await action(); } catch (e) { byId("status").textContent = String(e); }
  finally { busy = false; }
}
function render(page) {
  current = page;
  byId("title").textContent = page.title;
  byId("blocks").replaceChildren(...page.blocks.map((text, index) => {
    const section = document.createElement("section");
    const area = document.createElement("textarea");
    area.readOnly = true;
    area.value = text;
    area.rows = Math.max(2, Math.ceil(text.length / 80) + text.split("\n").length - 1);
    area.setAttribute("aria-label", "Textblock " + (index + 1));
    section.append(area, button("Auswahl markieren", () => run(async () => {
      const updated = await invoke("mark", {id: page.id, paragraph: index + 1,
        start: area.selectionStart, end: area.selectionEnd, displayed: area.value});
      render(updated);
      byId("status").textContent = "Markierung gespeichert";
    })));
    return section;
  }));
  byId("links").replaceChildren(...page.links.map(link =>
    button(link.label, () => navigate("open_page", {id: link.target_id}))));
  if (!page.links.length) byId("links").textContent = "Keine auflösbaren Normverweise";
  byId("annotations").replaceChildren(...page.annotations.map(a => {
    const li = document.createElement("li"); li.textContent = a.quote + (a.orphaned ? " (verwaist)" : ""); return li;
  }));
  byId("back").disabled = !history.length;
}
function navigate(command, args) {
  return run(async () => {
    const page = await invoke(command, args);
    if (current && current.id !== page.id) history.push(current.id);
    render(page);
  });
}
byId("start").onclick = () => navigate("open_bgb", {enbez: "§ 433"});
byId("refs").onclick = () => navigate("open_bgb", {enbez: "§ 437"});
byId("back").onclick = () => run(async () => {
  const page = await invoke("open_page", {id: history[history.length - 1]});
  history.pop(); render(page);
});
navigate("open_bgb", {enbez: "§ 433"});
