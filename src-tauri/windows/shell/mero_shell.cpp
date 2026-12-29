// Mero Packer's commands for the Windows 11 context menu.
//
// Explorer loads this DLL through the sparse package's COM registration and
// asks each command for its title, icon, state and, when clicked, to run the
// app with the right flag. Nothing here touches the registry: the package
// manifest (src-tauri/windows/msix/AppxManifest.xml) is the registration.
//
// The menu is one "Mero Packer" entry with a submenu. The submenu is built
// here, in EnumSubCommands, from the verbs the app can actually run from a
// command line: open, extract here, extract to folder, add to archive. A verb
// that the app cannot carry out is not offered, and a verb that makes no sense
// for the selection is hidden by GetState.

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <shlobj.h>
#include <shobjidl.h>
#include <shlwapi.h>

#include <new>
#include <string>
#include <utility>
#include <vector>

#pragma comment(lib, "ole32.lib")
#pragma comment(lib, "shell32.lib")
#pragma comment(lib, "shlwapi.lib")

namespace {

HMODULE g_module = nullptr;
volatile LONG g_objects = 0;

// The menu on a file or a folder.
const CLSID CLSID_MenuFiles =
    {0x8c3b1f2a, 0x4b7e, 0x4c1d, {0x9a, 0x55, 0x0e, 0x1d, 0x2c, 0x3b, 0x4a, 0x55}};
// The menu on a folder's background.
const CLSID CLSID_MenuBackground =
    {0x8c3b1f2a, 0x4b7e, 0x4c1d, {0x9a, 0x55, 0x0e, 0x1d, 0x2c, 0x3b, 0x4a, 0x56}};

enum class Verb {
  MenuFiles,
  MenuBackground,
  Open,
  ExtractHere,
  ExtractTo,
  AddZip,
  AddRar,
  AddSevenZ,
  AddTar,
  AddTarGz,
  ArchiveHere,
};

bool IsMenu(Verb verb) { return verb == Verb::MenuFiles || verb == Verb::MenuBackground; }

std::wstring ModuleDirectory() {
  wchar_t buffer[MAX_PATH * 4] = {};
  const DWORD length = GetModuleFileNameW(g_module, buffer, ARRAYSIZE(buffer));
  if (length == 0 || length >= ARRAYSIZE(buffer)) return std::wstring();
  std::wstring path(buffer, length);
  const size_t slash = path.find_last_of(L'\\');
  return slash == std::wstring::npos ? std::wstring() : path.substr(0, slash);
}

std::wstring ExePath() { return ModuleDirectory() + L"\\mero-packer.exe"; }

std::wstring FirstSelectedPath(IShellItemArray* items) {
  if (!items) return std::wstring();
  DWORD count = 0;
  if (FAILED(items->GetCount(&count)) || count == 0) return std::wstring();
  IShellItem* item = nullptr;
  if (FAILED(items->GetItemAt(0, &item)) || !item) return std::wstring();
  LPWSTR name = nullptr;
  std::wstring path;
  if (SUCCEEDED(item->GetDisplayName(SIGDN_FILESYSPATH, &name)) && name) {
    path.assign(name);
    CoTaskMemFree(name);
  }
  item->Release();
  return path;
}

bool IsArchive(const std::wstring& path) {
  static const wchar_t* const kExtensions[] = {
      L".7z",  L".zip", L".zipx", L".rar", L".tar", L".gz",
      L".tgz", L".bz2", L".xz",   L".zst", L".tar.gz", L".tar.bz2"};
  const wchar_t* extension = PathFindExtensionW(path.c_str());
  if (!extension || !*extension) return false;
  for (const wchar_t* candidate : kExtensions) {
    if (_wcsicmp(extension, candidate) == 0) return true;
  }
  // .tar.gz and friends have two dots; PathFindExtension only sees the last.
  const size_t dot = path.find_last_of(L'.');
  if (dot != std::wstring::npos) {
    const size_t previous = path.find_last_of(L'.', dot - 1);
    if (previous != std::wstring::npos) {
      const std::wstring doubleExtension = path.substr(previous);
      for (const wchar_t* candidate : kExtensions) {
        if (_wcsicmp(doubleExtension.c_str(), candidate) == 0) return true;
      }
    }
  }
  return false;
}

class CEnumCommands;

class CCommand final : public IExplorerCommand {
 public:
  CCommand(Verb verb, IShellItemArray* items) : verb_(verb) {
    if (items) {
      items_ = items;
      items_->AddRef();
    }
    InterlockedIncrement(&g_objects);
  }

  ~CCommand() {
    if (items_) items_->Release();
    InterlockedDecrement(&g_objects);
  }

  IFACEMETHODIMP QueryInterface(REFIID riid, void** result) override {
    if (!result) return E_POINTER;
    *result = nullptr;
    if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, __uuidof(IExplorerCommand))) {
      *result = static_cast<IExplorerCommand*>(this);
    }
    if (!*result) return E_NOINTERFACE;
    AddRef();
    return S_OK;
  }

  IFACEMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs_); }

  IFACEMETHODIMP_(ULONG) Release() override {
    const ULONG left = InterlockedDecrement(&refs_);
    if (left == 0) delete this;
    return left;
  }

  IFACEMETHODIMP GetTitle(IShellItemArray*, LPWSTR* name) override {
    if (!name) return E_POINTER;
    return SHStrDupW(Title(), name);
  }

  IFACEMETHODIMP GetIcon(IShellItemArray*, LPWSTR* icon) override {
    if (!icon) return E_POINTER;
    const std::wstring path = ExePath() + L",0";
    return SHStrDupW(path.c_str(), icon);
  }

  IFACEMETHODIMP GetToolTip(IShellItemArray*, LPWSTR* tip) override {
    if (tip) *tip = nullptr;
    return E_NOTIMPL;
  }

  IFACEMETHODIMP GetCanonicalName(GUID* name) override {
    if (!name) return E_POINTER;
    *name = GUID_NULL;
    return S_OK;
  }

  IFACEMETHODIMP GetState(IShellItemArray* items, BOOL, EXPCMDSTATE* state) override {
    if (!state) return E_POINTER;
    *state = ECS_ENABLED;

    // The menu itself is always offered. Inside it, the verbs that only work on
    // an archive stay out of the way for anything that is not one, so the menu
    // never offers "Extract Here" on a Word document.
    switch (verb_) {
      case Verb::Open:
      case Verb::ExtractHere:
      case Verb::ExtractTo: {
        const std::wstring path = FirstSelectedPath(items ? items : items_);
        if (path.empty() || !IsArchive(path)) *state = ECS_HIDDEN;
        break;
      }
      default:
        break;
    }
    return S_OK;
  }

  IFACEMETHODIMP Invoke(IShellItemArray* items, IBindCtx*) override {
    if (IsMenu(verb_)) return S_OK;

    const std::wstring path = FirstSelectedPath(items ? items : items_);
    if (path.empty()) return E_INVALIDARG;

    const std::wstring exe = ExePath();
    std::wstring arguments = Arguments();
    if (!arguments.empty()) arguments += L' ';
    arguments += L'"';
    arguments += path;
    arguments += L'"';

    const HINSTANCE launched =
        ShellExecuteW(nullptr, L"open", exe.c_str(), arguments.c_str(), nullptr, SW_SHOWNORMAL);
    return reinterpret_cast<INT_PTR>(launched) > 32 ? S_OK : E_FAIL;
  }

  IFACEMETHODIMP GetFlags(EXPCMDFLAGS* flags) override {
    if (!flags) return E_POINTER;
    *flags = IsMenu(verb_) ? ECF_HASSUBCOMMANDS : ECF_DEFAULT;
    return S_OK;
  }

  IFACEMETHODIMP EnumSubCommands(IEnumExplorerCommand** commands) override;

 private:
  const wchar_t* Title() const {
    switch (verb_) {
      case Verb::MenuFiles:
      case Verb::MenuBackground: return L"Mero Packer";
      case Verb::Open: return L"Open with Mero Packer";
      case Verb::ExtractHere: return L"Extract Here";
      case Verb::ExtractTo: return L"Extract to folder";
      case Verb::AddZip: return L"Add to zip";
      case Verb::AddRar: return L"Add to rar";
      case Verb::AddSevenZ: return L"Add to 7z";
      case Verb::AddTar: return L"Add to tar";
      case Verb::AddTarGz: return L"Add to tar.gz";
      case Verb::ArchiveHere: return L"Archive here";
    }
    return L"Mero Packer";
  }

  /// The switch, and the format when the verb names one.
  std::wstring Arguments() const {
    switch (verb_) {
      case Verb::Open: return L"";
      case Verb::ExtractHere: return L"--extract-here";
      case Verb::ExtractTo: return L"--extract-to";
      case Verb::AddZip: return L"--add-format zip";
      case Verb::AddRar: return L"--add-format rar";
      case Verb::AddSevenZ: return L"--add-format sevenZ";
      case Verb::AddTar: return L"--add-format tar";
      case Verb::AddTarGz: return L"--add-format tarGz";
      case Verb::ArchiveHere: return L"--archive-here";
      default: return L"";
    }
  }

  LONG refs_ = 1;
  Verb verb_;
  IShellItemArray* items_ = nullptr;

  friend class CEnumCommands;
};

class CEnumCommands final : public IEnumExplorerCommand {
 public:
  CEnumCommands(std::vector<Verb> verbs, IShellItemArray* items)
      : verbs_(std::move(verbs)), items_(items) {
    if (items_) items_->AddRef();
    InterlockedIncrement(&g_objects);
  }

  ~CEnumCommands() {
    if (items_) items_->Release();
    InterlockedDecrement(&g_objects);
  }

  IFACEMETHODIMP QueryInterface(REFIID riid, void** result) override {
    if (!result) return E_POINTER;
    *result = nullptr;
    if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, __uuidof(IEnumExplorerCommand))) {
      *result = static_cast<IEnumExplorerCommand*>(this);
    }
    if (!*result) return E_NOINTERFACE;
    AddRef();
    return S_OK;
  }

  IFACEMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs_); }

  IFACEMETHODIMP_(ULONG) Release() override {
    const ULONG left = InterlockedDecrement(&refs_);
    if (left == 0) delete this;
    return left;
  }

  IFACEMETHODIMP Next(ULONG count, IExplorerCommand** commands, ULONG* fetched) override {
    if (!commands) return E_POINTER;
    if (fetched) *fetched = 0;

    ULONG written = 0;
    while (written < count && index_ < verbs_.size()) {
      CCommand* command = new (std::nothrow) CCommand(verbs_[index_], items_);
      if (!command) return E_OUTOFMEMORY;

      IExplorerCommand* exposed = nullptr;
      const HRESULT created =
          command->QueryInterface(IID_IExplorerCommand, reinterpret_cast<void**>(&exposed));
      command->Release();
      if (FAILED(created)) return created;

      commands[written] = exposed;
      ++written;
      ++index_;
    }

    if (fetched) *fetched = written;
    return written == count ? S_OK : S_FALSE;
  }

  IFACEMETHODIMP Skip(ULONG count) override {
    index_ += count;
    return index_ < verbs_.size() ? S_OK : S_FALSE;
  }

  IFACEMETHODIMP Reset() override {
    index_ = 0;
    return S_OK;
  }

  IFACEMETHODIMP Clone(IEnumExplorerCommand** clone) override {
    if (!clone) return E_POINTER;
    *clone = nullptr;

    CEnumCommands* copy = new (std::nothrow) CEnumCommands(verbs_, items_);
    if (!copy) return E_OUTOFMEMORY;
    copy->index_ = index_;
    const HRESULT created =
        copy->QueryInterface(IID_IEnumExplorerCommand, reinterpret_cast<void**>(clone));
    copy->Release();
    return created;
  }

 private:
  LONG refs_ = 1;
  std::vector<Verb> verbs_;
  size_t index_ = 0;
  IShellItemArray* items_ = nullptr;
};

IFACEMETHODIMP CCommand::EnumSubCommands(IEnumExplorerCommand** commands) {
  if (!commands) return E_POINTER;
  *commands = nullptr;

  std::vector<Verb> verbs;
  switch (verb_) {
    case Verb::MenuFiles:
      verbs = {Verb::Open,     Verb::ExtractHere, Verb::ExtractTo, Verb::AddZip,
               Verb::AddRar,   Verb::AddSevenZ,  Verb::AddTar,    Verb::AddTarGz,
               Verb::ArchiveHere};
      break;
    case Verb::MenuBackground:
      verbs = {Verb::ArchiveHere};
      break;
    default:
      return E_NOTIMPL;
  }

  CEnumCommands* enumerator = new (std::nothrow) CEnumCommands(verbs, items_);
  if (!enumerator) return E_OUTOFMEMORY;
  const HRESULT created = enumerator->QueryInterface(IID_IEnumExplorerCommand,
                                                     reinterpret_cast<void**>(commands));
  enumerator->Release();
  return created;
}

class CClassFactory final : public IClassFactory {
 public:
  explicit CClassFactory(REFCLSID clsid) : clsid_(clsid) { InterlockedIncrement(&g_objects); }
  ~CClassFactory() { InterlockedDecrement(&g_objects); }

  IFACEMETHODIMP QueryInterface(REFIID riid, void** result) override {
    if (!result) return E_POINTER;
    *result = nullptr;
    if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_IClassFactory)) {
      *result = static_cast<IClassFactory*>(this);
    }
    if (!*result) return E_NOINTERFACE;
    AddRef();
    return S_OK;
  }

  IFACEMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs_); }

  IFACEMETHODIMP_(ULONG) Release() override {
    const ULONG left = InterlockedDecrement(&refs_);
    if (left == 0) delete this;
    return left;
  }

  IFACEMETHODIMP CreateInstance(IUnknown* outer, REFIID riid, void** result) override {
    if (outer) return CLASS_E_NOAGGREGATION;
    if (!result) return E_POINTER;
    *result = nullptr;

    Verb verb;
    if (IsEqualCLSID(clsid_, CLSID_MenuFiles)) {
      verb = Verb::MenuFiles;
    } else if (IsEqualCLSID(clsid_, CLSID_MenuBackground)) {
      verb = Verb::MenuBackground;
    } else {
      return CLASS_E_CLASSNOTAVAILABLE;
    }

    CCommand* command = new (std::nothrow) CCommand(verb, nullptr);
    if (!command) return E_OUTOFMEMORY;
    const HRESULT created = command->QueryInterface(riid, result);
    command->Release();
    return created;
  }

  IFACEMETHODIMP LockServer(BOOL lock) override {
    if (lock) {
      InterlockedIncrement(&g_objects);
    } else {
      InterlockedDecrement(&g_objects);
    }
    return S_OK;
  }

 private:
  LONG refs_ = 1;
  CLSID clsid_;
};

bool IsOneOfOurClasses(REFCLSID clsid) {
  return IsEqualCLSID(clsid, CLSID_MenuFiles) || IsEqualCLSID(clsid, CLSID_MenuBackground);
}

}  // namespace

extern "C" HRESULT __stdcall DllGetClassObject(REFCLSID clsid, REFIID riid, void** result) {
  if (!result) return E_POINTER;
  *result = nullptr;
  if (!IsOneOfOurClasses(clsid)) return CLASS_E_CLASSNOTAVAILABLE;
  CClassFactory* factory = new (std::nothrow) CClassFactory(clsid);
  if (!factory) return E_OUTOFMEMORY;
  const HRESULT created = factory->QueryInterface(riid, result);
  factory->Release();
  return created;
}

extern "C" HRESULT __stdcall DllCanUnloadNow() { return g_objects > 0 ? S_FALSE : S_OK; }

BOOL APIENTRY DllMain(HMODULE module, DWORD reason, LPVOID) {
  if (reason == DLL_PROCESS_ATTACH) {
    g_module = module;
    DisableThreadLibraryCalls(module);
  }
  return TRUE;
}
