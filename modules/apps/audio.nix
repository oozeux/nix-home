{ pkgs, inputs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Audio control / visualization
    pavucontrol
    qpwgraph
    pw-viz
    cava
    playerctl
    audacity
    easyeffects

    # Music
    inputs.sonora.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];
}
