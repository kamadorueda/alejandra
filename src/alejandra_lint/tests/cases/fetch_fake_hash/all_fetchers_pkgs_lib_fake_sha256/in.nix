{ fetchurl, pkgs, fetchzip, fetchFromGitHub, fetchgit, lib, fakeSha512 }: [
  (fetchurl { url = "u"; hash = pkgs.lib.fakeSha256; })
  (pkgs.fetchzip { url = "u"; hash = pkgs.lib.fakeSha256; })
  (fetchFromGitHub { url = "u"; hash = pkgs.lib.fakeSha256; })
  (fetchgit { url = "u"; hash = pkgs.lib.fakeSha256; })
  (fetchurl { url = "u"; sha256 = pkgs.lib.fakeSha256; })
  (pkgs.fetchzip { url = "u"; sha256 = pkgs.lib.fakeSha256; })
  (fetchFromGitHub { url = "u"; sha256 = pkgs.lib.fakeSha256; })
  (fetchgit { url = "u"; sha256 = pkgs.lib.fakeSha256; })
  (fetchurl { url = "u"; sha512 = pkgs.lib.fakeSha256; })
  (pkgs.fetchzip { url = "u"; sha512 = pkgs.lib.fakeSha256; })
  (fetchFromGitHub { url = "u"; sha512 = pkgs.lib.fakeSha256; })
  (fetchgit { url = "u"; sha512 = pkgs.lib.fakeSha256; })
]
