{ inputs, ... }:

{
  # NoctaliaShell Team Compositor
  imports = [ inputs.umbriel.nixosModules.default ];

  programs.umbriel.enable = true;
}