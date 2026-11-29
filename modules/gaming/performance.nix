{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Monitoring
    mangohud
    goverlay
  ];
}
