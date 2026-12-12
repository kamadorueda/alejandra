{ fetchurl, pkgs, fetchzip, fetchFromGitHub, fetchgit, lib, fakeSha512 }: [
  (fetchurl { url = "u"; hash = fakeSha512; })
  (pkgs.fetchzip { url = "u"; hash = fakeSha512; })
  (fetchFromGitHub { url = "u"; hash = fakeSha512; })
  (fetchgit { url = "u"; hash = fakeSha512; })
  (fetchurl { url = "u"; sha256 = fakeSha512; })
  (pkgs.fetchzip { url = "u"; sha256 = fakeSha512; })
  (fetchFromGitHub { url = "u"; sha256 = fakeSha512; })
  (fetchgit { url = "u"; sha256 = fakeSha512; })
  (fetchurl { url = "u"; sha512 = fakeSha512; })
  (pkgs.fetchzip { url = "u"; sha512 = fakeSha512; })
  (fetchFromGitHub { url = "u"; sha512 = fakeSha512; })
  (fetchgit { url = "u"; sha512 = fakeSha512; })
]
