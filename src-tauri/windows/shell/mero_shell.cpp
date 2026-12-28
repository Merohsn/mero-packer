// Mero Packer's commands for the Windows 11 context menu.
//
// Explorer loads this DLL through the sparse package's COM registration and
// asks each command for its title, icon, state and, when clicked, to run the
// app with the right flag. Nothing here touches the registry: the package
// manifest (src-tauri/windows/msix/AppxManifest.xml) is the registration.
//
// The four classes are one implementation with a different verb, so the code
// paths that matter (find the selection, build the command line) exist once.

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <shlobj.h>
#include <shobjidl.h>
#include <shlwapi.h>

#include <new>
#include <string>

#pragma comment(lib, "ole32.lib")
#pragma comment(lib, "shell32.lib")
#pragma comment(lib, "shlwapi.lib")

namespace {

HMODULE g_module = nullptr;
volatile LONG g_objects = 0;

// Extract Here
const CLSID CLSID_ExtractHere =
    {0x8c3b1f2a, 0x4b7e, 0x4c1d, {0x9a, 0x55, 0x0e, 0x1d, 0x2c, 0x3b, 0x4a, 0x51}};
// Extract to folder
const CLSID CLSID_ExtractTo =
    {0x8c3b1f2a, 0x4b7e, 0x4c1d, {0x9a, 0x55, 0x0e, 0x1d, 0x2c, 0x3b, 0x4a, 0x52}};
// Add to archive, on a file or a folder
const CLSID CLSID_AddToArchive =
    {0x8c3b1f2a, 0x4b7e, 0x4c1d, {0x9a, 0x55, 0x0e, 0x1d, 0x2c, 0x3b, 0x4a, 0x53}};
// Add to archive, on a folder background
const CLSID CLSID_AddToArchiveHere =
    {0x8c3b1f2a, 0x4b7e, 0x4c1d, {0x9a, 0x55, 0x0e, 0x1d, 0x2c, 0x3b, 0x4a, 0x54}};

enum class Verb { ExtractHere, ExtractTo, Add, AddFolder };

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
      L".7z", L".zip", L".zipx", L".rar",  L".tar",
      L".gz", L".tgz",  L".bz2", L".xz", L".zst"};
  const wchar_t* extension = PathFindExtensionW(path.c_str());
  if (!extension || !*extension) return false;
  for (const wchar_t* candidate : kExtensions) {
    if (_wcsicmp(extension, candidate) == 0) return true;
  }
  return false;
}

class CCommand final : public IExplorerCommand {
 public:
  explicit CCommand(Verb verb) : verb_(verb) { InterlockedIncrement(&g_objects); }
  ~CCommand() { InterlockedDecrement(&g_objects); }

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
    // The extract commands only make sense on something that is an archive, so
    // they stay out of the menu for a photo or a text file.
    if (verb_ == Verb::ExtractHere || verb_ == Verb::ExtractTo) {
      const std::wstring path = FirstSelectedPath(items);
      if (path.empty() || !IsArchive(path)) *state = ECS_HIDDEN;
    }
    return S_OK;
  }

  IFACEMETHODIMP Invoke(IShellItemArray* items, IBindCtx*) override {
    const std::wstring path = FirstSelectedPath(items);
    if (path.empty()) return E_INVALIDARG;
    const std::wstring exe = ExePath();
    const std::wstring arguments = std::wstring(Flag()) + L" \"" + path + L"\"";
    const HINSTANCE launched =
        ShellExecuteW(nullptr, L"open", exe.c_str(), arguments.c_str(), nullptr, SW_SHOWNORMAL);
    return reinterpret_cast<INT_PTR>(launched) > 32 ? S_OK : E_FAIL;
  }

  IFACEMETHODIMP GetFlags(EXPCMDFLAGS* flags) override {
    if (!flags) return E_POINTER;
    *flags = ECF_DEFAULT;
    return S_OK;
  }

  IFACEMETHODIMP EnumSubCommands(IEnumExplorerCommand** commands) override {
    if (commands) *commands = nullptr;
    return E_NOTIMPL;
  }

 private:
  const wchar_t* Title() const {
    switch (verb_) {
      case Verb::ExtractHere: return L"Extract Here";
      case Verb::ExtractTo: return L"Extract to folder";
      case Verb::Add:
      case Verb::AddFolder: return L"Add to archive...";
    }
    return L"Mero Packer";
  }

  const wchar_t* Flag() const {
    switch (verb_) {
      case Verb::ExtractHere: return L"--extract-here";
      case Verb::ExtractTo: return L"--extract-to";
      case Verb::Add: return L"--add";
      case Verb::AddFolder: return L"--add-folder";
    }
    return L"--extract-here";
  }

  LONG refs_ = 1;
  Verb verb_;
};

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
    if (IsEqualCLSID(clsid_, CLSID_ExtractHere)) {
      verb = Verb::ExtractHere;
    } else if (IsEqualCLSID(clsid_, CLSID_ExtractTo)) {
      verb = Verb::ExtractTo;
    } else if (IsEqualCLSID(clsid_, CLSID_AddToArchive)) {
      verb = Verb::Add;
    } else if (IsEqualCLSID(clsid_, CLSID_AddToArchiveHere)) {
      verb = Verb::AddFolder;
    } else {
      return CLASS_E_CLASSNOTAVAILABLE;
    }

    CCommand* command = new (std::nothrow) CCommand(verb);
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
  return IsEqualCLSID(clsid, CLSID_ExtractHere) || IsEqualCLSID(clsid, CLSID_ExtractTo) ||
         IsEqualCLSID(clsid, CLSID_AddToArchive) || IsEqualCLSID(clsid, CLSID_AddToArchiveHere);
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
