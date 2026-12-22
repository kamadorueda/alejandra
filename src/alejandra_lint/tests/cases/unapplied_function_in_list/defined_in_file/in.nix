let
  import = "import";
  map = "map";
in [
  import ./a.nix
  map (x: x) 1
]
