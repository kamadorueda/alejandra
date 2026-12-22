{
  lib,
  callPackage,
  fetchurl,
  fetchzip,
  optional,
  xs,
  path,
}: {
  a = [import callPackage];
  b = [fetchurl fetchzip];
  c = [callPackage xs];
  d = [lib.optional lib.optionals lib.optionalString];
  e = [(import ./a.nix) (callPackage ./b.nix {})];
  f = ["a" toString builtins.toJSON];
  g = [toString xs.a];
  h = [map (x: x)];
  i = [map (x: x) (y: y)];
  j = [fetchurl {name = "a";}];
  k = [import path];
  l = [optional xs.required xs.other];
}
