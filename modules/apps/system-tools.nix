{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Hardware / system controls
    opentabletdriver
    gnome-disk-utility
    brightnessctl
    liquidctl
    solaar
    # nvtopPackages.full

    # General system/data utilities
    jq
    socat
    poppler-utils
    squashfsTools

    # Screen Recording
    wf-recorder

    # XDG / audio clients
    xdg-utils
    xdg-user-dirs
    pulseaudio
  ];
}
