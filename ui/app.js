/* Mero Packer front end.
   No bundler, no framework: the page talks to the Rust commands through the
   Tauri global API, which is why tauri.conf.json sets withGlobalTauri. */

const { invoke } = window.__TAURI__.core;
const { open: openDialog, save: saveDialog } = window.__TAURI__.dialog;
const { listen } = window.__TAURI__.event;

const ARCHIVE_FILTERS = [
  {
    name: "Archives",
    extensions: ["7z", "zip", "zipx", "rar", "tar", "gz", "tgz", "bz2", "xz", "zst"],
  },
];

const STRINGS = {
  en: {
    open: "Open",
    extract: "Extract",
    extractTo: "Extract To",
    test: "Test",
    view: "View",
    delete: "Delete",
    find: "Find",
    wizard: "Wizard",
    info: "Info",
    repair: "Repair",
    type: "Type",
    folder: "Folder",
    file: "File",
    pageInterface: "Interface",
    pageIntegration: "Integration",
    colorMode: "Colour mode",
    themeSystem: "System default",
    themeLight: "Light",
    themeDark: "Dark",
    history: "History",
    keepHistory: "Keep archives history",
    historyDialogs: "Allow history in dialogs",
    toolbar: "Toolbar",
    tbSmall: "Small buttons",
    tbLarge: "Large buttons",
    tbText: "Show button text",
    misc: "Miscellaneous",
    alwaysOnTop: "Always on top",
    fullPaths: "Full paths in title bar",
    shellMenuLegend: "Explorer",
    win11Menu: "Windows 11 menu",
    add: "Add",
    name: "Name",
    size: "Size",
    packed: "Packed",
    modified: "Modified",
    ready: "Ready",
    noArchive: "No archive open",
    emptyTitle: "Nothing open",
    emptyBody:
      "Drop an archive here, or press Open. 7z, zip, rar, tar, tar.gz, tar.xz and single-file gz, bz2, xz and zst.",
    recentTitle: "Recent",
    extractTitle: "Extract",
    destination: "Destination",
    browse: "Browse",
    password: "Password (if the archive needs one)",
    onlySelected: "Only the selected files",
    cancel: "Cancel",
    addTitle: "Add to archive",
    source: "Files and folders",
    archiveFile: "Archive file",
    format: "Format",
    level: "Compression",
    levelStore: "Store",
    levelFast: "Fast",
    levelNormal: "Normal",
    levelBest: "Smallest",
    passwordOptional: "Password (optional)",
    settings: "Settings",
    shellMenu: "Explorer right-click entries (Extract Here, Extract to folder, Add to archive)",
    shellMenuHint: 'On Windows 11 these appear under "Show more options".',
    menuChecking: "Checking the Windows 11 menu…",
    menuActive: "Windows 11 menu: active",
    menuMissing: "Windows 11 menu: not registered",
    menuRepair: "Register now",
    menuStateHint:
      "The Windows 11 menu needs the package certificate trusted in a Local Computer store, which asks for administrator rights once.",
    menuFixed: "Windows 11 menu: registering…",
    close: "Close",
    ok: "OK",
    components: "Open-source components",
    opened: "Opened",
    extracted: "Extracted",
    created: "Archive created",
    working: "Working",
    pickArchive: "Choose an archive",
    pickDest: "Choose where to extract",
    pickSource: "Choose files or folders",
    pickOut: "Save archive as",
    noSelection: "Select a file first",
    findPlaceholder: "Part of a file name",
    findNothing: "Nothing matches",
    testTitle: "Test the archive",
    testRunning: "Reading every file back and checking its checksum…",
    testOk: "The archive is sound",
    testFailed: "The archive has a problem",
    entriesChecked: "Files checked",
    viewTooLarge: "This file is too large to preview here. Extract it to open it.",
    viewTruncated: "Showing the first part of the file.",
    viewBinary: "Binary file, shown as hex.",
    deleteTitle: "Delete from the archive",
    deleteBody: "These files will be removed from the archive itself, not from disk:",
    deleteRar: "RAR archives cannot be changed yet. Extract what you need instead.",
    deleteDone: "Removed from the archive",
    infoTitle: "Archive information",
    infoSelected: "Selected file",
    infoNothingSelected: "Nothing selected",
    infoFormat: "Format",
    infoFiles: "Files",
    infoFolders: "Folders",
    infoSize: "Size",
    infoPacked: "Packed",
    infoRatio: "Ratio",
    infoPath: "Path",
    infoModified: "Modified",
    repairTitle: "Repair",
    repairRunning: "Rebuilding from the recovery records…",
    repairOpen: "Show in folder",
    repairNothing: "Nothing to show",
    wizardTitle: "Create an archive",
    wizardStep1: "Choose what to put in the archive.",
    wizardStep2: "Name it and pick a format.",
    wizardStep3: "Done.",
    wizardFiles: "Files…",
    wizardFolder: "Folder…",
    wizardNext: "Next",
    wizardBack: "Back",
    wizardNothing: "Choose at least one file or folder first",
    wizardCreated: "Created",
    statusSelection: "selected",
    passwordTitle: "This archive needs a password",
    passwordLabel: "Password",
  },
  ar: {
    open: "فتح",
    extract: "استخراج",
    add: "إضافة",
    name: "الاسم",
    size: "الحجم",
    packed: "المضغوط",
    modified: "التعديل",
    ready: "جاهز",
    noArchive: "لا يوجد أرشيف مفتوح",
    emptyTitle: "لا شيء مفتوح",
    emptyBody:
      "أفلت أرشيفًا هنا أو اضغط فتح. 7z و zip و rar و tar و tar.gz و tar.xz وملفات gz و bz2 و xz و zst المفردة.",
    recentTitle: "الأخيرة",
    extractTitle: "استخراج",
    extractTo: "استخراج إلى",
    test: "اختبار",
    view: "عرض",
    delete: "حذف",
    find: "بحث",
    wizard: "معالج",
    info: "معلومات",
    repair: "إصلاح",
    type: "النوع",
    folder: "مجلد",
    file: "ملف",
    pageInterface: "الواجهة",
    pageIntegration: "التكامل",
    colorMode: "نمط الألوان",
    themeSystem: "حسب النظام",
    themeLight: "فاتح",
    themeDark: "داكن",
    history: "السجل",
    keepHistory: "احتفظ بسجل الأرشيفات",
    historyDialogs: "اسمح بالسجل في النوافذ",
    toolbar: "شريط الأدوات",
    tbSmall: "أزرار صغيرة",
    tbLarge: "أزرار كبيرة",
    tbText: "إظهار نص الأزرار",
    misc: "متفرقات",
    alwaysOnTop: "دائماً في المقدمة",
    fullPaths: "المسارات الكاملة في شريط العنوان",
    shellMenuLegend: "المستكشف",
    win11Menu: "قائمة ويندوز 11",
    destination: "المكان",
    browse: "استعراض",
    password: "كلمة المرور (إن كان الأرشيف يحتاجها)",
    onlySelected: "الملفات المحددة فقط",
    cancel: "إلغاء",
    addTitle: "إضافة إلى أرشيف",
    source: "الملفات والمجلدات",
    archiveFile: "ملف الأرشيف",
    format: "الصيغة",
    level: "الضغط",
    levelStore: "بلا ضغط",
    levelFast: "سريع",
    levelNormal: "عادي",
    levelBest: "أصغر حجم",
    passwordOptional: "كلمة المرور (اختياري)",
    settings: "الإعدادات",
    shellMenu: "إدخالات زر الفأرة الأيمن في المستكشف (استخراج هنا، استخراج إلى مجلد، إضافة إلى أرشيف)",
    shellMenuHint: "في ويندوز 11 تظهر تحت «خيارات أخرى».",
    menuChecking: "جارٍ فحص قائمة ويندوز 11…",
    menuActive: "قائمة ويندوز 11: مفعّلة",
    menuMissing: "قائمة ويندوز 11: غير مسجّلة",
    menuRepair: "سجّل الآن",
    menuStateHint:
      "تحتاج قائمة ويندوز 11 إلى شهادة الحزمة موثوقة في مخزن «الكمبيوتر المحلي»، وهذا يطلب صلاحيات المسؤول مرة واحدة.",
    menuFixed: "قائمة ويندوز 11: جارٍ التسجيل…",
    close: "إغلاق",
    ok: "موافق",
    components: "مكوّنات مفتوحة المصدر",
    opened: "تم الفتح",
    extracted: "تم الاستخراج",
    created: "تم إنشاء الأرشيف",
    working: "جارٍ العمل",
    pickArchive: "اختر أرشيفًا",
    pickDest: "اختر مكان الاستخراج",
    pickSource: "اختر ملفات أو مجلدات",
    pickOut: "احفظ الأرشيف باسم",
    noSelection: "حدد ملفًا أولًا",
    findPlaceholder: "جزء من اسم الملف",
    findNothing: "لا شيء مطابق",
    testTitle: "اختبار الأرشيف",
    testRunning: "جارٍ قراءة كل ملف والتحقق من بصمته…",
    testOk: "الأرشيف سليم",
    testFailed: "الأرشيف به مشكلة",
    entriesChecked: "ملفات تم فحصها",
    viewTooLarge: "هذا الملف أكبر من أن يُعرض هنا. استخرجه لفتحه.",
    viewTruncated: "يُعرض الجزء الأول من الملف.",
    viewBinary: "ملف ثنائي، يُعرض كأرقام سداسية عشرية.",
    deleteTitle: "حذف من الأرشيف",
    deleteBody: "ستُحذف هذه الملفات من الأرشيف نفسه، لا من القرص:",
    deleteRar: "لا يمكن تعديل أرشيفات RAR بعد. استخرج ما تحتاجه بدلًا من ذلك.",
    deleteDone: "تم الحذف من الأرشيف",
    infoTitle: "معلومات الأرشيف",
    infoSelected: "الملف المحدد",
    infoNothingSelected: "لا شيء محدد",
    infoFormat: "الصيغة",
    infoFiles: "الملفات",
    infoFolders: "المجلدات",
    infoSize: "الحجم",
    infoPacked: "المضغوط",
    infoRatio: "النسبة",
    infoPath: "المسار",
    infoModified: "التعديل",
    repairTitle: "إصلاح",
    repairRunning: "جارٍ إعادة البناء من سجلات الاستعادة…",
    repairOpen: "أظهر في المجلد",
    repairNothing: "لا شيء لعرضه",
    wizardTitle: "إنشاء أرشيف",
    wizardStep1: "اختر ما تريد وضعه في الأرشيف.",
    wizardStep2: "سمّه واختر الصيغة.",
    wizardStep3: "تم.",
    wizardFiles: "ملفات…",
    wizardFolder: "مجلد…",
    wizardNext: "التالي",
    wizardBack: "السابق",
    wizardNothing: "اختر ملفًا أو مجلدًا أولًا",
    wizardCreated: "تم الإنشاء",
    statusSelection: "محدد",
    passwordTitle: "هذا الأرشيف يحتاج كلمة مرور",
    passwordLabel: "كلمة المرور",
  },
};

const DEFAULTS = {
  theme: "system",
  toolbarSize: "large",
  toolbarText: true,
  alwaysOnTop: false,
  fullPaths: true,
  keepHistory: true,
  historyDialogs: true,
  recent: [],
};

const state = {
  lang: "en",
  archive: null,
  entries: [],
  cwd: "",
  filter: "",
  selected: new Set(),
  sort: { key: "path", ascending: true },
  inputs: [],
  settings: { ...DEFAULTS },
  lastDir: null,
  wizard: { step: 1 },
  dialogMode: false,
  busy: false,
};

const el = (id) => document.getElementById(id);

const t = (key) => (STRINGS[state.lang] && STRINGS[state.lang][key]) || STRINGS.en[key] || key;

/* ---------- paths ---------- */

function normalizeEntry(entry) {
  const raw = entry.path;
  const path = raw.replace(/\\/g, "/");
  return {
    raw,
    path,
    isDir: Boolean(entry.isDir) || path.endsWith("/"),
    size: entry.size || 0,
    packed: entry.packed || 0,
    modified: entry.modified || null,
  };
}

function basename(path) {
  const clean = path.replace(/[\\/]+$/, "");
  const parts = clean.split(/[\\/]/);
  return parts[parts.length - 1] || clean;
}

function dirname(path) {
  const clean = path.replace(/[\\/]+$/, "");
  const cut = Math.max(clean.lastIndexOf("/"), clean.lastIndexOf("\\"));
  return cut > 0 ? clean.slice(0, cut) : clean;
}

/* ---------- language and theme ---------- */

function applyLanguage() {
  const strings = STRINGS[state.lang];
  document.documentElement.lang = state.lang;
  document.documentElement.dir = state.lang === "ar" ? "rtl" : "ltr";
  el("btn-lang").textContent = state.lang === "en" ? "AR" : "EN";

  document.querySelectorAll("[data-i18n]").forEach((node) => {
    const key = node.dataset.i18n;
    if (strings[key]) node.textContent = strings[key];
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((node) => {
    const key = node.dataset.i18nPlaceholder;
    if (strings[key]) node.placeholder = strings[key];
  });

  renderStatus();
}

function applyTheme() {
  const theme = state.settings.theme || "system";
  if (theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;
}

function applyToolbar() {
  const bar = el("toolbar");
  bar.classList.toggle("small", state.settings.toolbarSize === "small");
  bar.classList.toggle("no-text", !state.settings.toolbarText);
}

async function applyAlwaysOnTop() {
  try {
    await invoke("set_always_on_top", { onTop: Boolean(state.settings.alwaysOnTop) });
  } catch (error) {
    /* a window that refuses is not worth a dialog */
  }
}

async function applyTitle() {
  const base = "Mero Packer";
  let title = base;
  if (state.archive) {
    title = state.settings.fullPaths ? `${state.archive.path} · ${base}` : `${basename(state.archive.path)} · ${base}`;
  }
  try {
    await invoke("set_window_title", { title });
  } catch (error) {
    /* ignore */
  }
}

/* ---------- settings ---------- */

let saveTimer = null;

function persist() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    const payload = { ...state.settings, lang: state.lang };
    invoke("save_settings", { settings: payload }).catch((error) => setStatus(String(error)));
  }, 250);
}

async function loadSettings() {
  try {
    const loaded = await invoke("load_settings");
    state.settings = { ...DEFAULTS, ...(loaded || {}) };
    if (!Array.isArray(state.settings.recent)) state.settings.recent = [];
    if (loaded && loaded.lang && STRINGS[loaded.lang]) state.lang = loaded.lang;
  } catch (error) {
    state.settings = { ...DEFAULTS };
  }
  applyTheme();
  applyToolbar();
  await applyAlwaysOnTop();
}

function settingsToControls() {
  const s = state.settings;
  const radios = document.querySelectorAll('input[name="theme"]');
  for (const radio of radios) radio.checked = radio.value === (s.theme || "system");
  el("keep-history").checked = Boolean(s.keepHistory);
  el("history-dialogs").checked = Boolean(s.historyDialogs);
  el("toolbar-size").value = s.toolbarSize === "small" ? "small" : "large";
  el("toolbar-text").checked = Boolean(s.toolbarText);
  el("always-on-top").checked = Boolean(s.alwaysOnTop);
  el("full-paths").checked = Boolean(s.fullPaths);
}

function rememberArchive(path) {
  state.lastDir = dirname(path);
  if (!state.settings.keepHistory) return;
  const recent = [path, ...state.settings.recent.filter((item) => item !== path)].slice(0, 8);
  state.settings.recent = recent;
  persist();
  renderRecent();
}

function renderRecent() {
  const box = el("recent");
  const list = el("recent-list");
  const items = state.settings.keepHistory ? state.settings.recent : [];
  list.replaceChildren();
  if (!items.length) {
    box.hidden = true;
    return;
  }
  box.hidden = false;
  for (const path of items) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "recent-item";
    button.textContent = basename(path);
    button.title = path;
    button.addEventListener("click", () => openArchive(path));
    list.append(button);
  }
}

/* ---------- helpers ---------- */

function formatSize(bytes) {
  if (!bytes) return "";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = value < 10 && unit > 0 ? 1 : 0;
  return `${value.toFixed(digits)} ${units[unit]}`;
}

function formatTime(seconds) {
  if (!seconds) return "";
  const date = new Date(seconds * 1000);
  if (Number.isNaN(date.getTime())) return "";
  const locale = state.lang === "ar" ? "ar-EG" : "en-GB";
  return date.toLocaleString(locale, {
    year: "numeric",
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function ratio(size, packed) {
  if (!size || !packed || packed >= size) return "";
  return `${Math.round((1 - packed / size) * 100)}%`;
}

function setStatus(text) {
  el("status-text").textContent = text;
}

function renderStatus() {
  if (!state.archive) {
    setStatus(t("ready"));
    el("status-summary").textContent = "";
    return;
  }
  const { fileCount, dirCount, totalSize, formatName } = state.archive;
  const selected = state.selected.size ? ` · ${state.selected.size} ${t("statusSelection")}` : "";
  el("status-summary").textContent = `${fileCount} · ${dirCount} · ${formatSize(totalSize)} · ${formatName}${selected}`;
}

/* ---------- list ---------- */

const TYPE_NAMES = {
  "7z": "7z archive",
  zip: "Zip archive",
  zipx: "Zip archive",
  rar: "RAR archive",
  tar: "Tar archive",
  gz: "Gzip archive",
  tgz: "Compressed tar",
  bz2: "Bzip2 archive",
  xz: "Xz archive",
  zst: "Zstandard archive",
  pdf: "PDF document",
  txt: "Text document",
  png: "PNG image",
  jpg: "JPEG image",
  jpeg: "JPEG image",
  exe: "Application",
  msi: "Windows Installer",
};

function typeLabel(entry) {
  if (entry.isDir) return t("folder");
  const name = entry.path.split("/").pop() || "";
  const dot = name.lastIndexOf(".");
  if (dot < 0) return t("file");
  const ext = name.slice(dot + 1).toLowerCase();
  return TYPE_NAMES[ext] || `${ext.toUpperCase()} ${t("file")}`;
}

/// The rows for the folder we are in, or every match while Find is open.
function visibleRows() {
  const query = state.filter.trim().toLowerCase();
  if (query) {
    return state.entries
      .filter((entry) => entry.path.toLowerCase().includes(query))
      .map((entry) => ({ ...entry, display: entry.path }));
  }

  const prefix = state.cwd;
  const dirs = new Map();
  const files = [];

  for (const entry of state.entries) {
    if (!entry.path.startsWith(prefix)) continue;
    const rest = entry.path.slice(prefix.length);
    if (!rest) continue;

    const slash = rest.indexOf("/");
    if (slash < 0) {
      if (entry.isDir) {
        const name = rest.replace(/\/+$/, "");
        if (name) dirs.set(name, { ...entry, display: name });
      } else {
        files.push({ ...entry, display: rest });
      }
      continue;
    }

    const top = rest.slice(0, slash);
    if (top && !dirs.has(top)) {
      dirs.set(top, {
        raw: `${prefix}${top}/`,
        path: `${prefix}${top}/`,
        isDir: true,
        size: 0,
        packed: 0,
        modified: null,
        display: top,
      });
    }
  }

  return [...dirs.values(), ...files];
}

function sortRows(rows) {
  const { key, ascending } = state.sort;
  const sorted = [...rows];
  sorted.sort((a, b) => {
    if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
    let result = 0;
    if (key === "size") result = a.size - b.size;
    else if (key === "packed") result = a.packed - b.packed;
    else if (key === "modified") result = (a.modified || 0) - (b.modified || 0);
    else result = a.display.localeCompare(b.display, state.lang);
    return ascending ? result : -result;
  });
  return sorted;
}

function renderList() {
  const rows = sortRows(visibleRows());
  state.visible = rows;
  const body = el("rows");
  body.replaceChildren();

  const fragment = document.createDocumentFragment();
  rows.forEach((entry, index) => {
    const tr = document.createElement("tr");
    tr.dataset.index = String(index);
    if (state.selected.has(entry.raw)) tr.classList.add("selected");

    const nameCell = document.createElement("td");
    nameCell.textContent = entry.display;
    if (entry.isDir) nameCell.classList.add("dir");

    const sizeCell = document.createElement("td");
    sizeCell.className = "num";
    sizeCell.textContent = entry.isDir ? "" : formatSize(entry.size);

    const packedCell = document.createElement("td");
    packedCell.className = "num";
    packedCell.textContent = entry.isDir ? "" : formatSize(entry.packed);

    const typeCell = document.createElement("td");
    typeCell.textContent = typeLabel(entry);

    const timeCell = document.createElement("td");
    timeCell.className = "num";
    timeCell.textContent = formatTime(entry.modified);

    tr.append(nameCell, sizeCell, packedCell, typeCell, timeCell);
    fragment.append(tr);
  });
  body.append(fragment);

  const hasArchive = Boolean(state.archive);
  el("list").hidden = !hasArchive;
  el("empty").hidden = hasArchive;
  if (!hasArchive) renderRecent();

  updateButtons();
  renderCrumbs();
  renderStatus();
}

function updateButtons() {
  const has = Boolean(state.archive);
  const one = state.selected.size === 1;
  const some = state.selected.size > 0;

  el("btn-extract").disabled = !has;
  el("btn-test").disabled = !has;
  el("btn-info").disabled = !has;
  el("btn-repair").disabled = !has;
  el("btn-find").disabled = !has;
  el("btn-view").disabled = !one;
  el("btn-delete").disabled = !some;
  el("btn-up").disabled = !has || (!state.cwd && !state.filter);
}

function renderCrumbs() {
  const nav = el("crumbs");
  nav.replaceChildren();

  if (!state.archive) {
    nav.hidden = true;
    return;
  }
  // At the root there is nothing to navigate, and the address bar above
  // already says which archive this is.
  if (!state.cwd && !state.filter) {
    nav.hidden = true;
    return;
  }
  nav.hidden = false;

  const root = document.createElement("button");
  root.type = "button";
  root.className = "crumb";
  root.textContent = basename(state.archive.path);
  root.addEventListener("click", () => enterDir(""));
  nav.append(root);

  let acc = "";
  for (const part of state.cwd.split("/").filter(Boolean)) {
    acc += `${part}/`;
    const target = acc;
    const sep = document.createElement("span");
    sep.className = "crumb-sep";
    sep.textContent = "›";
    nav.append(sep);

    const button = document.createElement("button");
    button.type = "button";
    button.className = "crumb";
    button.textContent = part;
    button.addEventListener("click", () => enterDir(target));
    nav.append(button);
  }

  if (state.filter) {
    const sep = document.createElement("span");
    sep.className = "crumb-sep";
    sep.textContent = "·";
    nav.append(sep);
    const chip = document.createElement("span");
    chip.className = "crumb-filter";
    chip.textContent = state.filter;
    nav.append(chip);
  }
}

function enterDir(path) {
  state.cwd = path;
  state.selected.clear();
  renderList();
}

function goUp() {
  if (state.filter) {
    closeFind();
    return;
  }
  if (!state.cwd) return;
  const parts = state.cwd.replace(/\/$/, "").split("/");
  parts.pop();
  enterDir(parts.length ? `${parts.join("/")}/` : "");
}

/* ---------- password ---------- */

/// Ask for a password, remembering the last one for this session so the same
/// archive is not asked twice.
function askPassword() {
  return new Promise((resolve) => {
    const dialog = el("dlg-password");
    const input = el("password-input");
    input.value = state.password || "";

    const finish = (value) => {
      el("password-go").removeEventListener("click", go);
      dialog.removeEventListener("close", closed);
      if (dialog.open) dialog.close();
      resolve(value);
    };
    const go = (event) => {
      event.preventDefault();
      finish(input.value || null);
    };
    const closed = () => finish(null);

    el("password-go").addEventListener("click", go);
    dialog.addEventListener("close", closed);
    dialog.showModal();
    input.focus();
  });
}

/// Run a call, and if it comes back asking for a password, ask and try once
/// more. Anything else is passed straight through.
async function withPassword(call) {
  try {
    return await call(state.password || null);
  } catch (error) {
    if (!/password/i.test(String(error))) throw error;
    const password = await askPassword();
    if (!password) throw error;
    state.password = password;
    return await call(password);
  }
}

/* ---------- actions ---------- */

function busy(message) {
  setStatus(message || `${t("working")}…`);
}

async function openArchive(path, password) {
  if (!path) return;
  busy();
  try {
    const info = await invoke("open_archive", { path, password: password || null });
    state.archive = info;
    state.entries = (info.entries || []).map(normalizeEntry);
    state.cwd = "";
    state.filter = "";
    state.password = null;
    el("find-input").value = "";
    el("findbar").hidden = true;
    state.selected.clear();
    el("archive-path").value = info.path;
    const chip = el("archive-format");
    chip.textContent = info.formatName;
    chip.hidden = false;
    rememberArchive(info.path);
    await applyTitle();
    renderList();
    setStatus(`${t("opened")}: ${info.fileCount}`);
  } catch (error) {
    setStatus(String(error));
  }
}

async function pickArchive() {
  const options = {
    multiple: false,
    directory: false,
    title: t("pickArchive"),
    filters: ARCHIVE_FILTERS,
  };
  if (state.settings.historyDialogs && state.lastDir) options.defaultPath = state.lastDir;
  const path = await openDialog(options);
  if (typeof path === "string") await openArchive(path);
}

async function extractArchive({ onlySelected }) {
  if (!state.archive) return;
  const dest = el("extract-dest").value || (await invoke("sibling_folder", { path: state.archive.path }));
  const password = el("extract-password").value || state.password || null;
  const only = onlySelected ? [...state.selected] : [];

  state.busy = true;
  el("dlg-extract").close();
  busy();
  try {
    await invoke("extract_archive", { path: state.archive.path, dest, only, password });
    setStatus(`${t("extracted")} → ${dest}`);
  } catch (error) {
    setStatus(String(error));
  } finally {
    state.busy = false;
    if (state.dialogMode) await invoke("quit_app");
  }
}

async function createArchive({ out, format, level, password, inputs }) {
  busy();
  try {
    await invoke("create_archive", { out, format, inputs, level, password: password || null });
    setStatus(`${t("created")}: ${out}`);
    if (state.dialogMode) {
      await invoke("quit_app");
      return true;
    }
    await openArchive(out);
    return true;
  } catch (error) {
    setStatus(String(error));
    if (state.dialogMode) await invoke("quit_app");
    return false;
  }
}

/* ---------- Test ---------- */

async function runTest() {
  if (!state.archive) return;
  el("test-state").textContent = t("testRunning");
  el("test-detail").hidden = true;
  el("dlg-test").showModal();
  busy(t("testRunning"));

  try {
    const report = await withPassword((password) =>
      invoke("test_archive", { path: state.archive.path, password }),
    );
    el("test-state").textContent = report.ok ? t("testOk") : t("testFailed");
    el("test-detail").textContent = `${report.message}\n\n${t("entriesChecked")}: ${report.entriesChecked}`;
    el("test-detail").hidden = false;
    setStatus(report.ok ? t("testOk") : t("testFailed"));
  } catch (error) {
    el("test-state").textContent = String(error);
    setStatus(String(error));
  }
}

/* ---------- View ---------- */

async function viewEntry(raw) {
  if (!state.archive) return;
  const entry = state.entries.find((item) => item.raw === raw);
  if (!entry || entry.isDir) return;

  el("view-name").textContent = entry.path;
  el("view-meta").textContent = `${typeLabel(entry)} · ${formatSize(entry.size)}`;
  el("view-body").textContent = `${t("working")}…`;
  el("dlg-view").showModal();

  try {
    const data = await withPassword((password) =>
      invoke("read_entry", {
        path: state.archive.path,
        member: entry.raw,
        password,
        maxBytes: 262144,
      }),
    );

    if (data.kind === "text") {
      el("view-body").textContent = data.text;
      el("view-meta").textContent = `${typeLabel(entry)} · ${formatSize(entry.size)}${
        data.truncated ? ` · ${t("viewTruncated")}` : ""
      }`;
    } else if (data.shown === 0 && entry.size > 0) {
      el("view-body").textContent = t("viewTooLarge");
    } else {
      el("view-body").textContent = data.hex;
      el("view-meta").textContent = `${typeLabel(entry)} · ${formatSize(entry.size)} · ${t("viewBinary")}`;
    }
  } catch (error) {
    el("view-body").textContent = String(error);
  }
}

/* ---------- Delete ---------- */

function openDelete() {
  if (!state.archive) return;
  const targets = [...state.selected];
  if (!targets.length) {
    setStatus(t("noSelection"));
    return;
  }

  const list = el("delete-list");
  list.replaceChildren();
  for (const raw of targets) {
    const item = document.createElement("li");
    item.textContent = raw;
    list.append(item);
  }

  const isRar = String(state.archive.formatName).toLowerCase() === "rar";
  el("delete-body").textContent = isRar ? t("deleteRar") : t("deleteBody");
  el("delete-list").hidden = isRar;
  el("delete-go").hidden = isRar;
  el("dlg-delete").showModal();
}

async function confirmDelete() {
  const targets = [...state.selected];
  el("dlg-delete").close();
  if (!targets.length) return;

  busy();
  try {
    await withPassword((password) =>
      invoke("delete_entries", {
        path: state.archive.path,
        members: targets,
        password,
      }),
    );
    const path = state.archive.path;
    state.selected.clear();
    await openArchive(path);
    setStatus(t("deleteDone"));
  } catch (error) {
    setStatus(String(error));
  }
}

/* ---------- Info ---------- */

function factList(target, pairs) {
  target.replaceChildren();
  for (const [label, value] of pairs) {
    const dt = document.createElement("dt");
    dt.textContent = label;
    const dd = document.createElement("dd");
    dd.textContent = value;
    target.append(dt, dd);
  }
}

function openInfo() {
  if (!state.archive) return;
  const info = state.archive;

  factList(el("info-archive"), [
    [t("infoPath"), info.path],
    [t("infoFormat"), info.formatName],
    [t("infoFiles"), String(info.fileCount)],
    [t("infoFolders"), String(info.dirCount)],
    [t("infoSize"), formatSize(info.totalSize) || "0"],
    [t("infoPacked"), formatSize(info.packedSize) || "0"],
    [t("infoRatio"), ratio(info.totalSize, info.packedSize) || "-"],
  ]);

  const selected = state.entries.filter((entry) => state.selected.has(entry.raw));
  if (selected.length === 1) {
    const entry = selected[0];
    factList(el("info-entry"), [
      [t("name"), entry.path],
      [t("type"), typeLabel(entry)],
      [t("infoSize"), entry.isDir ? "-" : formatSize(entry.size) || "0"],
      [t("infoPacked"), entry.isDir ? "-" : formatSize(entry.packed) || "0"],
      [t("infoRatio"), entry.isDir ? "-" : ratio(entry.size, entry.packed) || "-"],
      [t("infoModified"), formatTime(entry.modified) || "-"],
    ]);
  } else {
    factList(el("info-entry"), [[t("infoSelected"), selected.length ? `${selected.length}` : t("infoNothingSelected")]]);
  }

  el("dlg-info").showModal();
}

/* ---------- Repair ---------- */

async function runRepair() {
  if (!state.archive) return;
  el("repair-state").textContent = t("repairRunning");
  el("repair-log").hidden = true;
  el("repair-reveal").hidden = true;
  el("dlg-repair").showModal();
  busy(t("repairRunning"));

  try {
    const report = await invoke("repair_archive", { path: state.archive.path, password: null });
    el("repair-state").textContent = report.ok ? t("repairTitle") : t("testFailed");
    el("repair-log").textContent = report.message;
    el("repair-log").hidden = false;
    if (report.output) {
      const output = report.output;
      el("repair-reveal").hidden = false;
      el("repair-reveal").onclick = () => invoke("reveal", { path: output }).catch(() => {});
    }
    setStatus(report.ok ? t("created") : t("testFailed"));
  } catch (error) {
    el("repair-state").textContent = String(error);
    setStatus(String(error));
  }
}

/* ---------- Find ---------- */

function openFind() {
  el("findbar").hidden = false;
  el("find-input").focus();
  el("find-input").select();
}

function closeFind() {
  el("findbar").hidden = true;
  el("find-input").value = "";
  state.filter = "";
  el("find-count").textContent = "";
  renderList();
}

function applyFind(value) {
  state.filter = value;
  renderList();
  const rows = state.visible || [];
  el("find-count").textContent = value.trim()
    ? rows.length
      ? `${rows.length}`
      : t("findNothing")
    : "";
}

/* ---------- Wizard ---------- */

function wizardShow(step) {
  state.wizard.step = step;
  document.querySelectorAll("#wizard-steps .step").forEach((node) => {
    node.classList.toggle("current", Number(node.dataset.step) === step);
  });
  document.querySelectorAll(".wizard-page").forEach((page) => {
    page.hidden = Number(page.dataset.wizard) !== step;
  });
  el("wizard-back").hidden = step !== 2;
  el("wizard-next").textContent = step === 3 ? t("close") : t("wizardNext");
}

function openWizard() {
  state.inputs = [];
  el("wizard-list").replaceChildren();
  el("wizard-out").value = "";
  el("wizard-password").value = "";
  el("wizard-done").textContent = "";
  wizardShow(1);
  el("dlg-wizard").showModal();
}

function wizardAdd(paths) {
  state.inputs = [...new Set([...state.inputs, ...paths])];
  const list = el("wizard-list");
  list.replaceChildren();
  for (const path of state.inputs) {
    const item = document.createElement("li");
    item.textContent = path;
    list.append(item);
  }
  if (!el("wizard-out").value && state.inputs.length) {
    el("wizard-out").value = `${state.inputs[0].replace(/[\\/]+$/, "")}.7z`;
  }
}

async function wizardNext() {
  const step = state.wizard.step;

  if (step === 1) {
    if (!state.inputs.length) {
      setStatus(t("wizardNothing"));
      return;
    }
    wizardShow(2);
    return;
  }

  if (step === 2) {
    const out = el("wizard-out").value.trim();
    if (!out) {
      setStatus(t("pickOut"));
      return;
    }
    const ok = await createArchive({
      out,
      format: el("wizard-format").value,
      level: Number(el("wizard-level").value),
      password: el("wizard-password").value || null,
      inputs: state.inputs,
    });
    if (!ok) return;
    el("wizard-done").textContent = `${t("wizardCreated")}: ${out}`;
    wizardShow(3);
    return;
  }

  el("dlg-wizard").close();
}

/* ---------- shell verbs ---------- */

/// A shell launch owns the window: it becomes the dialog, it stays out of the
/// taskbar, and closing the dialog ends the process.
async function enterDialogMode(title, width, height) {
  state.dialogMode = true;
  document.body.classList.add("dialog-only");
  await invoke("prepare_dialog_window", { width, height, title });
}

async function runStartupVerb(verb) {
  if (verb.kind === "open") {
    await invoke("show_window");
    await openArchive(verb.path);
    return;
  }

  // Extract Here has nothing to ask, so it shows a small progress card and
  // then ends.
  if (verb.kind === "extractHere") {
    el("verb-overlay").hidden = false;
    el("verb-title").textContent = t("working");
    el("verb-detail").textContent = verb.path;
    await invoke("show_window");
    try {
      const dest = await invoke("sibling_folder", { path: verb.path });
      await invoke("extract_archive", { path: verb.path, dest, only: [], password: null });
    } catch (error) {
      el("verb-detail").textContent = String(error);
      setTimeout(() => invoke("quit_app"), 5000);
      return;
    }
    await invoke("quit_app");
    return;
  }

  // "Add to zip" and friends create the archive straight away, beside the
  // thing being archived, and end.
  if (verb.kind === "addFormat" || verb.kind === "archiveHere") {
    const format = verb.format || "sevenZ";
    await enterDialogMode(t("working"), 470, 220);
    el("verb-overlay").hidden = false;
    el("verb-title").textContent = t("working");
    el("verb-detail").textContent = verb.path;
    await invoke("show_window");
    try {
      const out = await invoke("archive_target", { path: verb.path, format });
      el("verb-detail").textContent = out;
      await invoke("create_archive", {
        out,
        format,
        inputs: [verb.path],
        level: 5,
        password: null,
      });
      await invoke("quit_app");
    } catch (error) {
      el("verb-title").textContent = t("testFailed");
      el("verb-detail").textContent = String(error);
      setTimeout(() => invoke("quit_app"), 6000);
    }
    return;
  }

  if (verb.kind === "extractTo") {
    await enterDialogMode(t("extractTitle"), 560, 470);
    el("extract-dest").value = "";
    el("extract-password").value = "";
    el("extract-selected").checked = false;
    // There is no selection to extract, so the checkbox has nothing to mean.
    el("extract-selected-label").closest("label").hidden = true;
    el("dlg-extract").showModal();
    await invoke("show_window");
    return;
  }

  if (verb.kind === "add" || verb.kind === "addFolder") {
    await enterDialogMode(t("addTitle"), 620, 560);
    state.inputs = [verb.path];
    el("add-source").value = verb.path;
    el("add-out").value = `${verb.path.replace(/[\\/]+$/, "")}.7z`;
    el("dlg-add").showModal();
    await invoke("show_window");
  }
}

/* ---------- settings dialog ---------- */

function wireSettingsTree() {
  const items = document.querySelectorAll(".tree-item");
  const pages = document.querySelectorAll(".settings-page");
  for (const item of items) {
    item.addEventListener("click", () => {
      for (const other of items) other.classList.toggle("current", other === item);
      for (const page of pages) page.hidden = page.dataset.page !== item.dataset.page;
    });
  }
}

async function refreshMenuState() {
  let registered = false;
  try {
    registered = await invoke("menu_registered");
  } catch (error) {
    registered = false;
  }
  el("menu-state-text").textContent = registered ? t("menuActive") : t("menuMissing");
  el("btn-register-menu").hidden = registered;
}

/* ---------- wiring ---------- */

function wire() {
  wireSettingsTree();

  el("btn-open").addEventListener("click", pickArchive);
  el("btn-open-2").addEventListener("click", pickArchive);

  el("btn-lang").addEventListener("click", () => {
    state.lang = state.lang === "en" ? "ar" : "en";
    applyLanguage();
    renderList();
    persist();
  });

  el("btn-up").addEventListener("click", goUp);

  el("btn-extract").addEventListener("click", () => {
    if (!state.archive) return setStatus(t("noSelection"));
    if (!el("extract-dest").value) el("extract-dest").value = "";
    el("extract-selected").checked = state.selected.size > 0;
    if (!el("extract-password").value && state.password) el("extract-password").value = state.password;
    el("extract-selected-label").textContent = `${t("onlySelected")} (${state.selected.size})`;
    el("dlg-extract").showModal();
  });

  el("extract-browse").addEventListener("click", async () => {
    const options = { directory: true, title: t("pickDest") };
    if (state.settings.historyDialogs && state.lastDir) options.defaultPath = state.lastDir;
    const dest = await openDialog(options);
    if (typeof dest === "string") el("extract-dest").value = dest;
  });

  el("extract-go").addEventListener("click", (event) => {
    event.preventDefault();
    extractArchive({ onlySelected: el("extract-selected").checked });
  });

  el("btn-add").addEventListener("click", () => {
    el("dlg-add").showModal();
  });

  el("add-browse").addEventListener("click", async () => {
    const paths = await openDialog({ multiple: true, directory: false, title: t("pickSource") });
    if (Array.isArray(paths) && paths.length) {
      state.inputs = paths;
      el("add-source").value = paths.join("; ");
      if (!el("add-out").value) el("add-out").value = `${paths[0]}.7z`;
    }
  });

  el("add-save").addEventListener("click", async () => {
    const out = await saveDialog({
      title: t("pickOut"),
      defaultPath: el("add-out").value || "archive.7z",
    });
    if (typeof out === "string") el("add-out").value = out;
  });

  el("add-go").addEventListener("click", async (event) => {
    event.preventDefault();
    const out = el("add-out").value;
    if (!out || !state.inputs.length) return;
    const format = el("add-format").value;
    const level = Number(el("add-level").value);
    const password = el("add-password").value || null;
    el("dlg-add").close();
    await createArchive({ out, format, level, password, inputs: state.inputs });
  });

  for (const id of ["dlg-add", "dlg-extract"]) {
    el(id).addEventListener("close", () => {
      if (state.dialogMode && !state.busy) invoke("quit_app");
    });
  }

  el("btn-test").addEventListener("click", runTest);
  el("test-close").addEventListener("click", () => el("dlg-test").close());

  el("btn-view").addEventListener("click", () => {
    const [first] = [...state.selected];
    if (first) viewEntry(first);
  });
  el("view-close").addEventListener("click", () => el("dlg-view").close());

  el("btn-delete").addEventListener("click", openDelete);
  el("delete-cancel").addEventListener("click", () => el("dlg-delete").close());
  el("delete-go").addEventListener("click", confirmDelete);

  el("btn-info").addEventListener("click", openInfo);
  el("info-close").addEventListener("click", () => el("dlg-info").close());

  el("btn-repair").addEventListener("click", runRepair);
  el("repair-close").addEventListener("click", () => el("dlg-repair").close());

  el("btn-find").addEventListener("click", openFind);
  el("find-close").addEventListener("click", closeFind);
  el("find-input").addEventListener("input", (event) => applyFind(event.target.value));

  el("btn-wizard").addEventListener("click", openWizard);
  el("wizard-cancel").addEventListener("click", () => el("dlg-wizard").close());
  el("wizard-back").addEventListener("click", () => wizardShow(1));
  el("wizard-next").addEventListener("click", wizardNext);
  el("wizard-files").addEventListener("click", async () => {
    const paths = await openDialog({ multiple: true, directory: false, title: t("pickSource") });
    if (Array.isArray(paths) && paths.length) wizardAdd(paths);
  });
  el("wizard-folder").addEventListener("click", async () => {
    const path = await openDialog({ directory: true, title: t("pickSource") });
    if (typeof path === "string") wizardAdd([path]);
  });
  el("wizard-save").addEventListener("click", async () => {
    const out = await saveDialog({
      title: t("pickOut"),
      defaultPath: el("wizard-out").value || "archive.7z",
    });
    if (typeof out === "string") el("wizard-out").value = out;
  });

  el("btn-settings").addEventListener("click", async () => {
    el("shell-menu").checked = await invoke("shell_menu_enabled");
    settingsToControls();
    el("dlg-settings").showModal();
    await refreshMenuState();
  });

  el("btn-register-menu").addEventListener("click", async () => {
    el("menu-state-text").textContent = t("menuFixed");
    el("menu-log").hidden = true;
    try {
      const report = await invoke("register_menu");
      el("menu-log").textContent = report;
      el("menu-log").hidden = false;
    } catch (error) {
      el("menu-log").textContent = String(error);
      el("menu-log").hidden = false;
    }
    await refreshMenuState();
  });

  el("shell-menu").addEventListener("change", async (event) => {
    try {
      await invoke("set_shell_menu", { enabled: event.target.checked });
    } catch (error) {
      setStatus(String(error));
    }
  });

  /* Interface settings: every control here changes the window at once and is
     written to settings.json. */
  document.querySelectorAll('input[name="theme"]').forEach((radio) => {
    radio.addEventListener("change", () => {
      if (!radio.checked) return;
      state.settings.theme = radio.value;
      applyTheme();
      persist();
    });
  });

  el("keep-history").addEventListener("change", (event) => {
    state.settings.keepHistory = event.target.checked;
    persist();
    renderRecent();
  });

  el("history-dialogs").addEventListener("change", (event) => {
    state.settings.historyDialogs = event.target.checked;
    persist();
  });

  el("toolbar-size").addEventListener("change", (event) => {
    state.settings.toolbarSize = event.target.value;
    applyToolbar();
    persist();
  });

  el("toolbar-text").addEventListener("change", (event) => {
    state.settings.toolbarText = event.target.checked;
    applyToolbar();
    persist();
  });

  el("always-on-top").addEventListener("change", (event) => {
    state.settings.alwaysOnTop = event.target.checked;
    applyAlwaysOnTop();
    persist();
  });

  el("full-paths").addEventListener("change", (event) => {
    state.settings.fullPaths = event.target.checked;
    applyTitle();
    persist();
  });

  el("btn-about").addEventListener("click", async () => {
    const info = await invoke("app_info");
    el("about-name").textContent = info.name;
    el("about-version").textContent = `${info.version} · Windows x64`;
    el("about-author").textContent = info.author;
    el("about-site").textContent = `${info.email} · ${info.handle} · ${info.site}`;
    const list = el("about-components");
    list.replaceChildren();
    for (const component of info.components) {
      const item = document.createElement("li");
      item.textContent = `${component.name} · ${component.licence} · ${component.usage}`;
      list.append(item);
    }
    el("dlg-about").showModal();
  });

  /* Selection: click, Ctrl-click, Shift-click. */
  let anchor = null;

  el("rows").addEventListener("click", (event) => {
    const row = event.target.closest("tr");
    if (!row) return;
    const index = Number(row.dataset.index);
    const entry = state.visible[index];
    if (!entry) return;

    if (event.shiftKey && anchor !== null) {
      const [from, to] = anchor < index ? [anchor, index] : [index, anchor];
      state.selected.clear();
      for (let i = from; i <= to; i += 1) state.selected.add(state.visible[i].raw);
    } else if (event.ctrlKey || event.metaKey) {
      if (state.selected.has(entry.raw)) state.selected.delete(entry.raw);
      else state.selected.add(entry.raw);
      anchor = index;
    } else {
      state.selected.clear();
      state.selected.add(entry.raw);
      anchor = index;
    }
    renderList();
  });

  el("rows").addEventListener("dblclick", (event) => {
    const row = event.target.closest("tr");
    if (!row) return;
    const entry = state.visible[Number(row.dataset.index)];
    if (!entry) return;
    if (entry.isDir) enterDir(entry.path);
    else viewEntry(entry.raw);
  });

  document.querySelectorAll(".list thead th").forEach((th) => {
    th.addEventListener("click", () => {
      const key = th.dataset.sort;
      if (!key) return;
      if (state.sort.key === key) state.sort.ascending = !state.sort.ascending;
      else state.sort = { key, ascending: true };
      renderList();
    });
  });

  const zone = el("drop-zone");
  listen("tauri://drag-over", () => zone.classList.add("drop-target"));
  listen("tauri://drag-leave", () => zone.classList.remove("drop-target"));
  listen("tauri://drag-drop", async (event) => {
    zone.classList.remove("drop-target");
    const paths = event.payload?.paths || [];
    if (paths.length === 1) await openArchive(paths[0]);
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !el("findbar").hidden && document.activeElement === el("find-input")) {
      closeFind();
    }
    if (event.key === "Backspace" && document.activeElement === document.body) goUp();
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "f" && state.archive) {
      event.preventDefault();
      openFind();
    }
  });
}

async function start() {
  await loadSettings();
  applyLanguage();
  wire();
  settingsToControls();
  renderList();

  try {
    const verb = await invoke("get_startup");
    if (verb) await runStartupVerb(verb);
  } catch (error) {
    setStatus(String(error));
  }
}

start();
