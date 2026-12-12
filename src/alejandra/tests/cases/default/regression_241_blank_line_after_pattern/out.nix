{
  lib,
  autoPatchelfHook,
  alsa-lib,
  stdenv,
  libXScrnSaver,
  makeWrapper,
  fetchurl,
  wrapGAppsHook,
  glib,
  glibc,
  gtk3,
  unzip,
  atomEnv,
  libuuid,
  at-spi2-atk,
  at-spi2-core,
  libdrm,
  mesa,
  libxkbcommon,
  libappindicator-gtk3,
  libxshmfence,
  libXdamage,
  nss,
}:

version: hashes: let
  name = "electron-${version}";
in
  true
