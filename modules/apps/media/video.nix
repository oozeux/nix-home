{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Video
    # mpv
    mpv-unwrapped
    vlc
    ffmpeg
    parabolic

    # Downloads
    aria2
  ];
}
