{
  lib,
  stdenv,
  cfg,
  a,
}: {
  b = [lib.optionals (a != null) [a]];
  c = with lib; [optionals stdenv.isLinux [a]];
  d = [lib.optional cfg.enable a];
  e = [lib.optionalString a.fooSupport ["x"]];
  f = [lib.optional stdenv.hostPlatform.isDarwin a];
}
