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
    tbLock: "Lock toolbars",
    misc: "Miscellaneous",
    alwaysOnTop: "Always on top",
    fullPaths: "Full paths in title bar",
    taskbarProgress: "Taskbar progress bar",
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
    tbLock: "تثبيت الأشرطة",
    misc: "متفرقات",
    alwaysOnTop: "دائماً في المقدمة",
    fullPaths: "المسارات الكاملة في شريط العنوان",
    taskbarProgress: "شريط التقدم في شريط المهام",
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
  },
};

const state = {
  lang: localStorage.getItem("mero-packer-lang") || "en",
  archive: null,
  rows: [],
  selected: new Set(),
  sort: { key: "path", ascending: true },
  inputs: [],
};

const el = (id) => document.getElementById(id);

/* ---------- language ---------- */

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

const t = (key) => (STRINGS[state.lang] && STRINGS[state.lang][key]) || key;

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
  el("status-summary").textContent = `${fileCount} · ${dirCount} · ${formatSize(totalSize)} · ${formatName}`;
}

/* ---------- list ---------- */

function sortedRows() {
  const { key, ascending } = state.sort;
  const rows = [...state.rows];
  rows.sort((a, b) => {
    let result = 0;
    if (key === "path") result = a.path.localeCompare(b.path, state.lang);
    else if (key === "size") result = a.size - b.size;
    else if (key === "packed") result = a.packed - b.packed;
    else result = (a.modified || 0) - (b.modified || 0);
    return ascending ? result : -result;
  });
  return rows;
}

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
  const name = entry.path.split(/[\\/]/).pop() || "";
  const dot = name.lastIndexOf(".");
  if (dot < 0) return t("file");
  const ext = name.slice(dot + 1).toLowerCase();
  return TYPE_NAMES[ext] || `${ext.toUpperCase()} ${t("file")}`;
}

function renderList() {
  const rows = sortedRows();
  const body = el("rows");
  body.replaceChildren();

  const fragment = document.createDocumentFragment();
  for (const entry of rows) {
    const tr = document.createElement("tr");
    tr.dataset.path = entry.path;
    if (state.selected.has(entry.path)) tr.classList.add("selected");

    const nameCell = document.createElement("td");
    nameCell.textContent = entry.path;
    if (entry.isDir) nameCell.classList.add("dir");

    const sizeCell = document.createElement("td");
    sizeCell.className = "num";
    sizeCell.textContent = entry.isDir ? "" : formatSize(entry.size);

    const typeCell = document.createElement("td");
    typeCell.textContent = typeLabel(entry);

    const timeCell = document.createElement("td");
    timeCell.className = "num";
    timeCell.textContent = formatTime(entry.modified);

    tr.append(nameCell, sizeCell, typeCell, timeCell);
    fragment.append(tr);
  }
  body.append(fragment);

  const hasArchive = Boolean(state.archive);
  el("list").hidden = !hasArchive;
  el("empty").hidden = hasArchive;
  el("btn-extract").disabled = !hasArchive;
  renderStatus();
}

/* ---------- actions ---------- */

async function openArchive(path, password) {
  if (!path) return;
  setStatus(`${t("working")}…`);
  try {
    const info = await invoke("open_archive", { path, password: password || null });
    state.archive = info;
    state.rows = info.entries;
    state.selected.clear();
    el("archive-path").value = info.path;
    const chip = el("archive-format");
    chip.textContent = info.formatName;
    chip.hidden = false;
    renderList();
    setStatus(`${t("opened")}: ${info.fileCount}`);
  } catch (error) {
    setStatus(String(error));
  }
}

async function pickArchive() {
  const path = await openDialog({
    multiple: false,
    directory: false,
    title: t("pickArchive"),
    filters: ARCHIVE_FILTERS,
  });
  if (typeof path === "string") await openArchive(path);
}

async function extractArchive({ onlySelected }) {
  if (!state.archive) return;
  const dest = el("extract-dest").value || (await invoke("sibling_folder", { path: state.archive.path }));
  const password = el("extract-password").value || null;
  const only = onlySelected ? [...state.selected] : [];

  el("dlg-extract").close();
  setStatus(`${t("working")}…`);
  try {
    await invoke("extract_archive", { path: state.archive.path, dest, only, password });
    setStatus(`${t("extracted")} → ${dest}`);
  } catch (error) {
    setStatus(String(error));
  }
}

async function createArchive() {
  const out = el("add-out").value;
  if (!out || state.inputs.length === 0) return;

  const format = el("add-format").value;
  const level = Number(el("add-level").value);
  const password = el("add-password").value || null;

  el("dlg-add").close();
  setStatus(`${t("working")}…`);
  try {
    await invoke("create_archive", { out, format, inputs: state.inputs, level, password });
    setStatus(`${t("created")}: ${out}`);
    await openArchive(out);
  } catch (error) {
    setStatus(String(error));
  }
}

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

/* ---------- shell verbs ---------- */

async function runStartupVerb(verb) {
  el("verb-overlay").hidden = false;
  el("verb-title").textContent = t("working");
  el("verb-detail").textContent = verb.path;

  try {
    if (verb.kind === "open") {
      el("verb-overlay").hidden = true;
      await openArchive(verb.path);
      return;
    }
    if (verb.kind === "extractHere") {
      const dest = await invoke("sibling_folder", { path: verb.path });
      await invoke("extract_archive", { path: verb.path, dest, only: [], password: null });
    } else if (verb.kind === "extractTo") {
      const dest = await openDialog({ directory: true, title: t("pickDest") });
      if (typeof dest === "string") {
        await invoke("extract_archive", { path: verb.path, dest, only: [], password: null });
      }
    } else if (verb.kind === "add") {
      state.inputs = [verb.path];
      el("add-source").value = verb.path;
      el("add-out").value = `${verb.path}.7z`;
      el("verb-overlay").hidden = true;
      el("dlg-add").showModal();
      return;
    } else if (verb.kind === "addFolder") {
      state.inputs = [verb.path];
      el("add-source").value = verb.path;
      el("add-out").value = `${verb.path.replace(/[\\/]+$/, "")}.7z`;
      el("verb-overlay").hidden = true;
      el("dlg-add").showModal();
      return;
    }
  } catch (error) {
    el("verb-detail").textContent = String(error);
    setTimeout(() => window.__TAURI__.window.getCurrentWindow().close(), 4000);
    return;
  }
  window.__TAURI__.window.getCurrentWindow().close();
}

/* ---------- wiring ---------- */

function wire() {
  wireSettingsTree();
  el("btn-open").addEventListener("click", pickArchive);
  el("btn-open-2").addEventListener("click", pickArchive);

  el("btn-lang").addEventListener("click", () => {
    state.lang = state.lang === "en" ? "ar" : "en";
    localStorage.setItem("mero-packer-lang", state.lang);
    applyLanguage();
    renderList();
  });

  el("btn-extract").addEventListener("click", () => {
    if (!state.archive) return setStatus(t("noSelection"));
    if (!el("extract-dest").value) el("extract-dest").value = "";
    el("extract-selected").checked = state.selected.size > 0;
    el("dlg-extract").showModal();
  });

  el("extract-browse").addEventListener("click", async () => {
    const dest = await openDialog({ directory: true, title: t("pickDest") });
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

  el("add-go").addEventListener("click", (event) => {
    event.preventDefault();
    createArchive();
  });

  el("btn-settings").addEventListener("click", async () => {
    el("shell-menu").checked = await invoke("shell_menu_enabled");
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
      item.textContent = `${component.name} — ${component.licence} — ${component.usage}`;
      list.append(item);
    }
    el("dlg-about").showModal();
  });

  el("rows").addEventListener("click", (event) => {
    const row = event.target.closest("tr");
    if (!row) return;
    const path = row.dataset.path;
    if (event.ctrlKey || event.metaKey) {
      if (state.selected.has(path)) state.selected.delete(path);
      else state.selected.add(path);
    } else {
      state.selected.clear();
      state.selected.add(path);
    }
    renderList();
  });

  document.querySelectorAll(".list thead th").forEach((th) => {
    th.addEventListener("click", () => {
      const key = th.dataset.sort;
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
}

async function start() {
  applyLanguage();
  wire();
  renderList();

  try {
    const verb = await invoke("get_startup");
    if (verb) await runStartupVerb(verb);
  } catch (error) {
    setStatus(String(error));
  }
}

start();
