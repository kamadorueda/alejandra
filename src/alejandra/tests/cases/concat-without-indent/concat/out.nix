{
  test =
    {foo = "foo";}
    // {
      bar = "bar";
      baz = 1;
    };
  test1 = {
    foo = "foo";
    bar = 1;
  }
  // {
    bar = "bar";
    baz = 1;
  };
  test2 = ''
    foo
  ''
  ++ ''
    bar
  '';
  foobar = ["foo" "bar"] ++ bar;
  list = [
    "foo"
    "bar"
  ]
  ++ bar;
  short = a // b;
  three = {
    a = 1;
    b = 2;
  }
  // x
  // {
    c = 3;
    d = 4;
  };
}
