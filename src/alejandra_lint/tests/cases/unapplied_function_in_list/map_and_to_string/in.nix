{cfg, xs}: {
  a = [map (x: x + 1) xs];
  b = ["--port" toString cfg.port];
  c = ["-j" toString 4];
}
