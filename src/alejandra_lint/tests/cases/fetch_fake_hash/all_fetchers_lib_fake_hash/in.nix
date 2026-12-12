{ fetchurl, pkgs, fetchzip, fetchFromGitHub, fetchgit, lib, fakeSha512 }: [
  (fetchurl { url = "u"; hash = lib.fakeHash; })
  (pkgs.fetchzip { url = "u"; hash = lib.fakeHash; })
  (fetchFromGitHub { url = "u"; hash = lib.fakeHash; })
  (fetchgit { url = "u"; hash = lib.fakeHash; })
  (fetchurl { url = "u"; sha256 = lib.fakeHash; })
  (pkgs.fetchzip { url = "u"; sha256 = lib.fakeHash; })
  (fetchFromGitHub { url = "u"; sha256 = lib.fakeHash; })
  (fetchgit { url = "u"; sha256 = lib.fakeHash; })
  (fetchurl { url = "u"; sha512 = lib.fakeHash; })
  (pkgs.fetchzip { url = "u"; sha512 = lib.fakeHash; })
  (fetchFromGitHub { url = "u"; sha512 = lib.fakeHash; })
  (fetchgit { url = "u"; sha512 = lib.fakeHash; })
]
