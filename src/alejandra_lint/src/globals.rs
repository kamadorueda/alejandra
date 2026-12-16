//! Names that Nix defines without `builtins.`.

/// The names that Nix defines without `builtins.`
/// (checked with Nix 2.34), and all the `__` aliases of the builtins.
const GLOBALS: &[&str] = &[
    "abort",
    "baseNameOf",
    "break",
    "builtins",
    "derivation",
    "derivationStrict",
    "dirOf",
    "false",
    "fetchGit",
    "fetchMercurial",
    "fetchTarball",
    "fetchTree",
    "fromTOML",
    "import",
    "isNull",
    "map",
    "null",
    "placeholder",
    "removeAttrs",
    "scopedImport",
    "throw",
    "toString",
    "true",
];

pub(crate) fn is_global(name: &str) -> bool {
    name.starts_with("__") || GLOBALS.contains(&name)
}
