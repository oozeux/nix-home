{ pkgs, ... }:

{
  programs.zsh.enable = true;

  programs.fzf = {
    keybindings = true;
    fuzzyCompletion = true;
  };

  environment.systemPackages = with pkgs; [
    # Terminal Emulators
    # alacritty
    # ghostty
    # wezterm
    foot
    kitty

    # Prompt
    starship

    # CLI Tools
    btop
    #bottom
    #eza
    fastfetch
    fd
    ripgrep
    yazi
    neovim
    #tmux
  ];
}
