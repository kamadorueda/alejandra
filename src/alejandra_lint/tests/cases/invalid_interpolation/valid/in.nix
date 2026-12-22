let
  x = 1;
in {
  ${null} = 1;
  a.${null}.b = 2;
  b = rec {${null} = 1;};
  c = "${{outPath = "a";}}";
  d = "${{__toString = _: "a";}}";
  e = "${./a}${"b"}${x}";
  f = ''''${1}'';
  g = "\${1}";
  h = "$${1}";
  i = "${rec {__overrides = {outPath = "z";};}}";
  j = "${{${x} = "a";}}";
}
