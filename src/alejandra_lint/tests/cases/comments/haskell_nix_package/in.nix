let
  buildDepError = pkg: throw "missing ${pkg}";
in
  {
    system,
    flags,
    pkgs,
    hsPkgs,
    pkgconfPkgs,
    ...
  }:
    {
      package = {
        specVersion = "2.2";
      };
      components.library.depends = pkgs.lib.optionals (!(!flags.test)) [
        (hsPkgs."base" or (buildDepError "base"))
      ];
    }
    // rec {src = ./.;}
