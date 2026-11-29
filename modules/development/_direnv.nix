{ ... }:

{
  programs.direnv = {
    enable = true;
    #loadInNixShell = true;
    #direnvrcExtra = "";
    nix-direnv.enable = true;
  };
}
