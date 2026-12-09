{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  packages = with pkgs; [
    topcoat-cli
    gcc
    sqlite
  ];
}
