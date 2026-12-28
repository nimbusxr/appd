// Asks for data at the address the page is at, and lists what every panel there says.
const r = await fetch(location.href, { headers: { accept: "application/json" } });
const { panels = [] } = await r.json();
for (const { text } of panels.flatMap((p) => p.blocks)) if (text) document.querySelector("ul").append(Object.assign(document.createElement("li"), { textContent: text }));
