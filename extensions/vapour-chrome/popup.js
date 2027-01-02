const VAPOUR_THEMES = {
  stardust: {
    title: "Stardust",
    bg: "#0b0d14",
    surface: "#131722",
    fg: "#e9ecf4",
    fgMuted: "#9aa3b8",
    accent: "#e2b46b",
    accentAlt: "#8aa6f8",
    accentFg: "#0b0d14",
    border: "#262d42",
    urgent: "#e87a82",
  },
  mosslight: {
    title: "Mosslight",
    bg: "#0c1411",
    surface: "#14201b",
    fg: "#e5efe9",
    fgMuted: "#95ab9e",
    accent: "#9ad489",
    accentAlt: "#d6c57a",
    accentFg: "#0a120e",
    border: "#24382f",
    urgent: "#e5807c",
  },
  lilywater: {
    title: "Lily Water",
    bg: "#0a1418",
    surface: "#122127",
    fg: "#e4f1f3",
    fgMuted: "#92abb0",
    accent: "#69c9c4",
    accentAlt: "#8fb6e8",
    accentFg: "#081214",
    border: "#213a42",
    urgent: "#e8848c",
  },
  moss: {
    title: "Moss",
    bg: "#0d1610",
    surface: "#16241b",
    fg: "#e6f2e8",
    fgMuted: "#94ab99",
    accent: "#6ed894",
    accentAlt: "#b8d87e",
    accentFg: "#09120c",
    border: "#253b2d",
    urgent: "#e27d78",
  },
  starlight: {
    title: "Starlight",
    bg: "#120f20",
    surface: "#1d1833",
    fg: "#eeeafc",
    fgMuted: "#a49bc4",
    accent: "#b79aff",
    accentAlt: "#f0a6d4",
    accentFg: "#100c1b",
    border: "#342b57",
    urgent: "#f08498",
  },
  lily: {
    title: "Lily",
    bg: "#f2f6f4",
    surface: "#e4ece8",
    fg: "#182520",
    fgMuted: "#4a6158",
    accent: "#2d7360",
    accentAlt: "#4a7c9b",
    accentFg: "#f6faf8",
    border: "#c4d4cc",
    urgent: "#b8404d",
  },
  stormglow: {
    title: "Stormglow",
    bg: "#0f1218",
    surface: "#191e28",
    fg: "#eaeef6",
    fgMuted: "#98a2b5",
    accent: "#f0a943",
    accentAlt: "#6ea8e5",
    accentFg: "#120e08",
    border: "#2c3445",
    urgent: "#e86f73",
  },
  dionysus: {
    title: "Dionysus",
    bg: "#282c34",
    surface: "#292d35",
    fg: "#9cdef2",
    fgMuted: "#7fa4b8",
    accent: "#61afef",
    accentAlt: "#56b6c2",
    accentFg: "#282c34",
    border: "#3b4252",
    urgent: "#e06c75",
  },
};

const THEME_ORDER = [
  "stardust",
  "mosslight",
  "lilywater",
  "moss",
  "starlight",
  "lily",
  "stormglow",
  "dionysus",
];

const els = {
  activeThemeLabel: document.getElementById("active-theme-label"),
  shieldStatus: document.getElementById("shield-status"),
  blockedCount: document.getElementById("blocked-count"),
  adblockToggle: document.getElementById("adblock-toggle"),
  resetCountBtn: document.getElementById("reset-count-btn"),
  scanTabBtn: document.getElementById("scan-tab-btn"),
  urlDownloadForm: document.getElementById("url-download-form"),
  downloadUrlInput: document.getElementById("download-url-input"),
  downloadStatus: document.getElementById("download-status"),
  mediaList: document.getElementById("media-list"),
  themeGrid: document.getElementById("theme-grid"),
  syncThemeBtn: document.getElementById("sync-theme-btn"),
  themeStatus: document.getElementById("theme-status"),
};

function isHttpUrl(rawUrl) {
  if (typeof rawUrl !== "string" || !rawUrl.trim()) {
    return false;
  }
  try {
    const parsed = new URL(rawUrl.trim());
    return parsed.protocol === "https:" || parsed.protocol === "http:";
  } catch {
    return false;
  }
}

function setStatus(element, text, isError = false) {
  element.textContent = text;
  element.classList.toggle("is-error", isError);
}

function applyTheme(slug) {
  const key = Object.hasOwn(VAPOUR_THEMES, slug) ? slug : "stardust";
  const palette = VAPOUR_THEMES[key];
  const root = document.documentElement.style;
  root.setProperty("--bg", palette.bg);
  root.setProperty("--surface", palette.surface);
  root.setProperty("--fg", palette.fg);
  root.setProperty("--fg-muted", palette.fgMuted);
  root.setProperty("--accent", palette.accent);
  root.setProperty("--accent-alt", palette.accentAlt);
  root.setProperty("--accent-fg", palette.accentFg);
  root.setProperty("--border", palette.border);
  root.setProperty("--border-focus", palette.accent);
  root.setProperty("--urgent", palette.urgent);

  els.activeThemeLabel.textContent = palette.title;
  const buttons = els.themeGrid.querySelectorAll(".theme-btn");
  for (const btn of buttons) {
    btn.setAttribute("aria-pressed", String(btn.dataset.theme === key));
  }
}

function renderShieldState(state) {
  const enabled = Boolean(state.adblockEnabled);
  els.adblockToggle.setAttribute("aria-checked", String(enabled));
  els.shieldStatus.textContent = enabled ? "Active" : "Paused";
  els.blockedCount.textContent = String(state.blockedCount ?? 0);
}

function renderThemeButtons() {
  const fragment = document.createDocumentFragment();
  for (const slug of THEME_ORDER) {
    const palette = VAPOUR_THEMES[slug];
    const button = document.createElement("button");
    button.type = "button";
    button.className = "theme-btn";
    button.dataset.theme = slug;
    button.setAttribute("aria-pressed", "false");

    const swatch = document.createElement("span");
    swatch.className = "theme-swatch";
    swatch.style.backgroundColor = palette.accent;
    swatch.setAttribute("aria-hidden", "true");

    const label = document.createElement("span");
    label.textContent = palette.title;

    button.append(swatch, label);
    button.addEventListener("click", async () => {
      await selectTheme(slug);
    });
    fragment.appendChild(button);
  }
  els.themeGrid.replaceChildren(fragment);
}

async function sendMessage(payload) {
  return chrome.runtime.sendMessage(payload);
}

async function selectTheme(slug) {
  applyTheme(slug);
  setStatus(els.themeStatus, "");
  try {
    const res = await sendMessage({ type: "SET_THEME", themeSlug: slug });
    if (!res?.ok) {
      setStatus(els.themeStatus, res?.error || "Could not save theme.", true);
      return;
    }
    setStatus(els.themeStatus, `Applied ${VAPOUR_THEMES[res.state.themeSlug].title}.`);
  } catch {
    setStatus(els.themeStatus, "Failed to save theme.", true);
  }
}

async function triggerDownload(url) {
  const trimmed = url.trim();
  if (!isHttpUrl(trimmed)) {
    setStatus(els.downloadStatus, "Only https:// or http:// URLs are allowed.", true);
    return;
  }
  setStatus(els.downloadStatus, "Starting download…");
  try {
    const res = await sendMessage({ type: "START_DOWNLOAD", url: trimmed });
    if (!res?.ok) {
      setStatus(els.downloadStatus, res?.error || "Download failed.", true);
      return;
    }
    setStatus(els.downloadStatus, "Download started.");
  } catch {
    setStatus(els.downloadStatus, "Download failed.", true);
  }
}

function renderMediaItems(items) {
  els.mediaList.replaceChildren();
  if (!items.length) {
    return;
  }
  const fragment = document.createDocumentFragment();
  for (const item of items) {
    const li = document.createElement("li");
    li.className = "media-item";

    const meta = document.createElement("div");
    meta.className = "media-meta";

    const name = document.createElement("span");
    name.className = "media-name";
    name.textContent = item.label;
    name.title = item.url;

    const kind = document.createElement("span");
    kind.className = "media-kind";
    kind.textContent = item.kind;

    meta.append(name, kind);

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "btn-secondary";
    btn.textContent = "Save";
    btn.addEventListener("click", async () => {
      await triggerDownload(item.url);
    });

    li.append(meta, btn);
    fragment.appendChild(li);
  }
  els.mediaList.appendChild(fragment);
}

// Executed inside the active http/https tab via chrome.scripting.executeScript.
function scanPageForMedia() {
  const FILE_EXT_RE =
    /\.(mp4|webm|mkv|mov|avi|mp3|flac|wav|ogg|m4a|opus|pdf|zip|tar|gz|xz|7z|iso|AppImage|dmg|deb|rpm|png|jpe?g|webp|svg)(?:[?#]|$)/i;
  const seen = new Set();
  const results = [];

  function pushItem(rawUrl, kind) {
    if (!rawUrl || typeof rawUrl !== "string") {
      return;
    }
    let resolved;
    try {
      resolved = new URL(rawUrl, window.location.href);
    } catch {
      return;
    }
    if (resolved.protocol !== "https:" && resolved.protocol !== "http:") {
      return;
    }
    const href = resolved.href;
    if (seen.has(href)) {
      return;
    }
    seen.add(href);
    const segments = resolved.pathname.split("/").filter(Boolean);
    const lastSeg = segments.length ? decodeURIComponent(segments[segments.length - 1]) : resolved.hostname;
    results.push({
      url: href,
      kind,
      label: lastSeg.slice(0, 64) || resolved.hostname,
    });
  }

  for (const video of document.querySelectorAll("video")) {
    pushItem(video.currentSrc || video.src, "video");
    for (const source of video.querySelectorAll("source[src]")) {
      pushItem(source.getAttribute("src"), "video");
    }
  }

  for (const audio of document.querySelectorAll("audio")) {
    pushItem(audio.currentSrc || audio.src, "audio");
    for (const source of audio.querySelectorAll("source[src]")) {
      pushItem(source.getAttribute("src"), "audio");
    }
  }

  for (const anchor of document.querySelectorAll("a[href]")) {
    const href = anchor.getAttribute("href");
    if (!href) {
      continue;
    }
    if (anchor.hasAttribute("download") || FILE_EXT_RE.test(href)) {
      pushItem(href, "file");
    }
  }

  return results.slice(0, 40);
}

async function handleScanTab() {
  setStatus(els.downloadStatus, "Scanning active tab…");
  try {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
    if (!tab?.id || !isHttpUrl(tab.url)) {
      renderMediaItems([]);
      setStatus(els.downloadStatus, "Scanning only works on http:// or https:// tabs.", true);
      return;
    }

    const injected = await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      func: scanPageForMedia,
    });

    const items = Array.isArray(injected?.[0]?.result)
      ? injected[0].result.filter((entry) => entry && isHttpUrl(entry.url))
      : [];

    renderMediaItems(items);
    if (items.length === 0) {
      setStatus(els.downloadStatus, "No downloadable media or files detected.");
    } else {
      setStatus(els.downloadStatus, `Found ${items.length} item${items.length === 1 ? "" : "s"}.`);
    }
  } catch {
    renderMediaItems([]);
    setStatus(els.downloadStatus, "Cannot scan this page.", true);
  }
}

async function init() {
  renderThemeButtons();

  els.adblockToggle.addEventListener("click", async () => {
    const nextEnabled = els.adblockToggle.getAttribute("aria-checked") !== "true";
    try {
      const res = await sendMessage({ type: "SET_ADBLOCK", enabled: nextEnabled });
      if (res?.ok && res.state) {
        renderShieldState(res.state);
      }
    } catch {
      setStatus(els.downloadStatus, "Could not toggle ad blocker.", true);
    }
  });

  els.resetCountBtn.addEventListener("click", async () => {
    try {
      const res = await sendMessage({ type: "RESET_BLOCKED_COUNT" });
      if (res?.ok && res.state) {
        renderShieldState(res.state);
      }
    } catch {
      setStatus(els.downloadStatus, "Could not reset counter.", true);
    }
  });

  els.scanTabBtn.addEventListener("click", handleScanTab);

  els.urlDownloadForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    await triggerDownload(els.downloadUrlInput.value);
  });

  els.syncThemeBtn.addEventListener("click", async () => {
    setStatus(els.themeStatus, "Checking local desktop…");
    try {
      const res = await sendMessage({ type: "SYNC_LOCAL_THEME" });
      if (res?.ok && res.synced && res.state) {
        applyTheme(res.state.themeSlug);
        setStatus(els.themeStatus, `Synced ${VAPOUR_THEMES[res.state.themeSlug].title}.`);
      } else {
        setStatus(els.themeStatus, "Desktop theme endpoint offline.");
      }
    } catch {
      setStatus(els.themeStatus, "Desktop theme endpoint offline.");
    }
  });

  try {
    const res = await sendMessage({ type: "GET_STATE" });
    if (res?.ok && res.state) {
      applyTheme(res.state.themeSlug);
      renderShieldState(res.state);
    } else {
      applyTheme("stardust");
    }
  } catch {
    applyTheme("stardust");
  }
}

init();
