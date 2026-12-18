{
  f = a: b: c:
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    || bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    && cccccccccccccccccccccccccccccc;
  pkgs = import <nixpkgs> {};
  g = mkDerivation rec {
    a = 1;
  };
  h =
    someFunction
    arg1
    arg2
    arg3
  ;
  i =
    with pkgs;
    with lib; {
      a = 1;
    }
  ;
  short = 1;
  list = [1 2];
  # comment
  j =
    # about the value
    someFunction
    arg1
    arg2
  ;
  inherit
    (pgks)
    bash
    lib
    ;
}
