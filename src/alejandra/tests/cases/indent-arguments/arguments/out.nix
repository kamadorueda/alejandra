{
  foo =
    someFunction
      arg1
      arg2
      arg3;
  short = f a b;
  x = ''
    otherModules=${
      pkgs.writeText "other-modules.json"
        (l.toJSON
          (l.mapAttrs
            (pname: subOutputs: pkg)
            outputs.subPackages))
    }
  '';
  y = mkDerivation rec {
    a = 1;
  };
  z =
    callPackage ./foo.nix {
      inherit a;
    }
      extra;
  w = f
    {
      a = 1;
    }
    {
      b = 2;
    };
}
