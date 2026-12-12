{
  single = {
    a,
    b,
  }:
  x: y: x + y;
  blank = {
    a,
    b,
  }:

  x: y: x + y;
  inline = {
    a,
    b,
  }: x: y: x + y;
  nested = {
    a,
    b,
  }:

  {
    c,
    d,
  }:

  x: y: x + y;
  bind = args @ {
    a,
    b,
  }:

  x: y: x + y;
}
