const { listen } = window.__TAURI__.event;

async function init() {
  const logEl = document.getElementById("event-log");
  const statusEl = document.getElementById("status");

  statusEl.textContent = "Status: Listening for Raw Input...";

  await listen("raw-key", (event) => {
    const { scancode, vkey, flags, is_up } = event.payload;

    const row = document.createElement("div");
    row.className = "log-row";
    row.innerHTML = `
      <span>${scancode}</span>
      <span>${vkey}</span>
      <span class="${is_up ? "up" : "down"}">${is_up ? "UP" : "DOWN"}</span>
    `;

    logEl.insertBefore(row, logEl.firstChild);

    // Keep log short
    if (logEl.children.length > 20) {
      logEl.removeChild(logEl.lastChild);
    }
  });
}

init();
