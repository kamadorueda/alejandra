[
  (type == "path"
    && lib.isStorePath (lib.removeSuffix "/" constructedArgs.path))
  (a == b
    && c)
  (a + b
    && c)
  (a
    -> b
    && c)
  (a
    && b
    && c)
  (a
    || b
    || c)
  (1
    |> builtins.add 2
    |> builtins.mul 3)
  (builtins.add 1 <| builtins.mul 2
    <| 3)
]
