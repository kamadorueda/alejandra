{
  test = {
  inherit (pkgs.lib) attrsets strings;};
  list = [
    "a"
    "b"
  ];
  value =
    "kept short";
  commented = [
    "a" # first
    "b"
  ];

  grouped = {
    inherit a;
  };
}
