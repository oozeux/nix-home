{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Images
    nomacs
    imagemagick
    # inkscape-with-extensions
    # gimp
    #krita

    # Metadata
    exiftool
    c2patool
  ];
}
