{ fetchurl, pkgs, fetchzip, fetchFromGitHub, fetchgit, lib, fakeSha512 }: [
  (fetchurl { url = "u"; hash = ""; })
  (pkgs.fetchzip { url = "u"; hash = ""; })
  (fetchFromGitHub { url = "u"; hash = ""; })
  (fetchgit { url = "u"; hash = ""; })
  (fetchurl { url = "u"; sha256 = ""; })
  (pkgs.fetchzip { url = "u"; sha256 = ""; })
  (fetchFromGitHub { url = "u"; sha256 = ""; })
  (fetchgit { url = "u"; sha256 = ""; })
  (fetchurl { url = "u"; sha512 = ""; })
  (pkgs.fetchzip { url = "u"; sha512 = ""; })
  (fetchFromGitHub { url = "u"; sha512 = ""; })
  (fetchgit { url = "u"; sha512 = ""; })
]
