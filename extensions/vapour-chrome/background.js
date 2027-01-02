const RULESET_ID = "vapour_adblock";
const LOCAL_THEME_URL = "http://127.0.0.1:41923/theme.json";
const DEFAULT_THEME_SLUG = "stardust";

const KNOWN_THEMES = new Set([
  "stardust",
  "mosslight",
  "lilywater",
  "moss",
  "starlight",
  "lily",
  "stormglow",
  "dionysus",
]);

const THEME_BADGE_COLORS = {
  stardust: "#e2b46b",
  mosslight: "#9ad489",
  lilywater: "#69c9c4",
  moss: "#6ed894",
  starlight: "#b79aff",
  lily: "#2d7360",
  stormglow: "#f0a943",
  dionysus: "#61afef",
};

const STORAGE_DEFAULTS = {
  adblockEnabled: true,
  blockedCount: 0,
  themeSlug: DEFAULT_THEME_SLUG,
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

function normalizeThemeSlug(value) {
  if (typeof value !== "string") {
    return null;
  }
  const slug = value.trim().toLowerCase();
  return KNOWN_THEMES.has(slug) ? slug : null;
}

function formatBadgeCount(count) {
  if (!Number.isFinite(count) || count <= 0) {
    return "";
  }
  if (count > 999) {
    return "999+";
  }
  return String(Math.floor(count));
}

async function getState() {
  const stored = await chrome.storage.local.get(STORAGE_DEFAULTS);
  const themeSlug = normalizeThemeSlug(stored.themeSlug) || DEFAULT_THEME_SLUG;
  const adblockEnabled = Boolean(stored.adblockEnabled);
  const blockedCount = Number.isFinite(stored.blockedCount) ? Math.max(0, Math.floor(stored.blockedCount)) : 0;
  return { adblockEnabled, blockedCount, themeSlug };
}

async function updateBadge(adblockEnabled, blockedCount, themeSlug) {
  try {
    if (adblockEnabled) {
      await chrome.action.setBadgeText({ text: formatBadgeCount(blockedCount) });
      await chrome.action.setBadgeBackgroundColor({
        color: THEME_BADGE_COLORS[themeSlug] || THEME_BADGE_COLORS[DEFAULT_THEME_SLUG],
      });
    } else {
      await chrome.action.setBadgeText({ text: "OFF" });
      await chrome.action.setBadgeBackgroundColor({ color: "#4d5566" });
    }
  } catch (err) {
    console.warn("VapourOS: failed to update badge", err);
  }
}

async function syncAdblockRuleset(enabled) {
  try {
    await chrome.declarativeNetRequest.updateEnabledRulesets({
      enableRulesetIds: enabled ? [RULESET_ID] : [],
      disableRulesetIds: enabled ? [] : [RULESET_ID],
    });
  } catch (err) {
    console.warn("VapourOS: failed to update ruleset state", err);
  }
}

async function fetchLocalThemeSlug() {
  const controller = new AbortController();
  const timeoutId = setTimeout(() => controller.abort(), 1200);
  try {
    const response = await fetch(LOCAL_THEME_URL, {
      method: "GET",
      cache: "no-store",
      signal: controller.signal,
    });
    if (!response.ok) {
      return null;
    }
    const payload = await response.json();
    const candidate = payload?.theme ?? payload?.slug ?? payload?.name;
    return normalizeThemeSlug(candidate);
  } catch {
    return null;
  } finally {
    clearTimeout(timeoutId);
  }
}

chrome.runtime.onInstalled.addListener(async () => {
  try {
    const current = await getState();
    await chrome.storage.local.set(current);
    await syncAdblockRuleset(current.adblockEnabled);
    await updateBadge(current.adblockEnabled, current.blockedCount, current.themeSlug);
  } catch (err) {
    console.warn("VapourOS: onInstalled setup failed", err);
  }
});

chrome.runtime.onStartup.addListener(async () => {
  try {
    const current = await getState();
    await syncAdblockRuleset(current.adblockEnabled);
    await updateBadge(current.adblockEnabled, current.blockedCount, current.themeSlug);
  } catch (err) {
    console.warn("VapourOS: onStartup sync failed", err);
  }
});

if (chrome.declarativeNetRequest?.onRuleMatchedDebug) {
  chrome.declarativeNetRequest.onRuleMatchedDebug.addListener(async (info) => {
    try {
      if (info?.rule?.rulesetId !== RULESET_ID) {
        return;
      }
      const state = await getState();
      if (!state.adblockEnabled) {
        return;
      }
      const nextCount = state.blockedCount + 1;
      await chrome.storage.local.set({ blockedCount: nextCount });
      await updateBadge(true, nextCount, state.themeSlug);
    } catch (err) {
      console.warn("VapourOS: failed to record blocked match", err);
    }
  });
}

chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
  (async () => {
    try {
      if (!message || typeof message.type !== "string") {
        sendResponse({ ok: false, error: "Invalid message." });
        return;
      }

      switch (message.type) {
        case "GET_STATE": {
          const state = await getState();
          sendResponse({ ok: true, state });
          return;
        }

        case "SET_ADBLOCK": {
          const enabled = Boolean(message.enabled);
          await chrome.storage.local.set({ adblockEnabled: enabled });
          await syncAdblockRuleset(enabled);
          const state = await getState();
          await updateBadge(state.adblockEnabled, state.blockedCount, state.themeSlug);
          sendResponse({ ok: true, state });
          return;
        }

        case "RESET_BLOCKED_COUNT": {
          await chrome.storage.local.set({ blockedCount: 0 });
          const state = await getState();
          await updateBadge(state.adblockEnabled, state.blockedCount, state.themeSlug);
          sendResponse({ ok: true, state });
          return;
        }

        case "SET_THEME": {
          const themeSlug = normalizeThemeSlug(message.themeSlug);
          if (!themeSlug) {
            sendResponse({ ok: false, error: "Unknown theme." });
            return;
          }
          await chrome.storage.local.set({ themeSlug });
          const state = await getState();
          await updateBadge(state.adblockEnabled, state.blockedCount, state.themeSlug);
          sendResponse({ ok: true, state });
          return;
        }

        case "SYNC_LOCAL_THEME": {
          const syncedSlug = await fetchLocalThemeSlug();
          if (!syncedSlug) {
            const state = await getState();
            sendResponse({ ok: true, synced: false, state });
            return;
          }
          await chrome.storage.local.set({ themeSlug: syncedSlug });
          const state = await getState();
          await updateBadge(state.adblockEnabled, state.blockedCount, state.themeSlug);
          sendResponse({ ok: true, synced: true, state });
          return;
        }

        case "START_DOWNLOAD": {
          const url = typeof message.url === "string" ? message.url.trim() : "";
          if (!isHttpUrl(url)) {
            sendResponse({ ok: false, error: "Enter a valid https:// or http:// URL." });
            return;
          }
          const downloadId = await chrome.downloads.download({
            url,
            saveAs: Boolean(message.saveAs),
          });
          sendResponse({ ok: true, downloadId });
          return;
        }

        default:
          sendResponse({ ok: false, error: "Unsupported action." });
      }
    } catch (err) {
      sendResponse({ ok: false, error: err?.message || "Unexpected extension error." });
    }
  })();
  return true;
});
