{
  imports = [
    import ./a.nix
  ];
  b = [import <b>];
  c = [ builtins.import ../c ];
}
