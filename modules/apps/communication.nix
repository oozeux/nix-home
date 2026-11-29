{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    discord
    #discord-ptb
    #discord-canary
    telegram-desktop
    thunderbird
    #vesktop
  ];
}
