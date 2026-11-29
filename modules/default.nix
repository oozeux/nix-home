{ lib, ... }:

let
  root = toString ./.;

  isModule = path:
    let
      rel = lib.removePrefix "${root}/" (toString path);
      parts = lib.splitString "/" rel;
    in
    lib.hasSuffix ".nix" rel
    && rel != "default.nix"
    && !(lib.any (lib.hasPrefix "_") parts)
    && !(lib.hasPrefix "hardware/gpu/" rel);
in
{
  imports = lib.filter isModule (lib.filesystem.listFilesRecursive ./.);
}
