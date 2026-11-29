{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Proton
    protonplus
    protontricks

    # Wine
    wineWow64Packages.stable
    #winetricks
  ];
}
