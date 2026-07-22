# Syro OS Themes

This directory contains theme definitions for the Syro OS desktop environment.

## Overview

Themes define the visual appearance of the Syro OS desktop including:
- Colors (primary, secondary, background, foreground, etc.)
- Fonts (default, heading, monospace, UI)
- Sizes (spacing, padding, border radius, control heights)
- Borders and shadows
- Icons and cursors

## Theme Structure

Each theme is stored in its own subdirectory with the following structure:
themes/
├── default/
│ └── theme.toml
├── dark/
│ └── theme.toml
├── high-contrast/
│ └── theme.toml
└── custom/
└── theme.toml

text

## Theme Configuration

### Basic Structure

```toml
[theme]
name = "Default"
variant = "light"  # light, dark, high-contrast
description = "Default Syro OS theme"
author = "Syro OS Team"
version = "1.0.0"

[colors]
primary = "#2196F3"
secondary = "#757575"
background = "#FFFFFF"
foreground = "#212121"
border = "#E0E0E0"
shadow = "#00000040"
success = "#4CAF50"
warning = "#FF9800"
error = "#F44336"
info = "#2196F3"
link = "#1A73E8"
hover_background = "#0000000C"
active_background = "#00000018"
selected_background = "#2196F330"
disabled_background = "#EEEEEE"
disabled_foreground = "#9E9E9E"

[fonts]
default = { family = "sans-serif", size = 12, bold = false, italic = false }
heading = { family = "sans-serif", size = 18, bold = true, italic = false }
monospace = { family = "monospace", size = 12, bold = false, italic = false }
ui = { family = "sans-serif", size = 12, bold = false, italic = false }

[sizes]
small = 4
medium = 8
large = 16
xl = 24
xxl = 32
radius = 4
border_width = 1
icon = 24
control_height = 36
control_padding = 8

[borders]
default = { style = "solid", width = 1, color = "#CCCCCC", radius = 0 }
focus = { style = "solid", width = 2, color = "#2196F3", radius = 0 }
error = { style = "solid", width = 1, color = "#F44336", radius = 0 }
success = { style = "solid", width = 1, color = "#4CAF50", radius = 0 }

[shadows]
small = { offset_x = 0, offset_y = 1, blur = 3, spread = 0, color = "#00000020" }
medium = { offset_x = 0, offset_y = 4, blur = 6, spread = 0, color = "#00000040" }
large = { offset_x = 0, offset_y = 8, blur = 16, spread = 0, color = "#00000060" }

[icons]
theme = "default"
size = 24
color = "foreground"

[cursors]
theme = "default"
size = 24
Available Themes
Default (Light)
Clean, modern light theme

Blue primary color

Suitable for well-lit environments

Dark
Dark background with light text

Blue accent color

Reduces eye strain in low-light conditions

High Contrast
High contrast colors for accessibility

White text on black background

Clear borders and indicators

Creating Custom Themes
Create a new directory under themes/

Copy and modify an existing theme.toml

Set the theme name and variant

Customize colors, fonts, sizes, etc.

Add any custom assets (icons, cursors) if needed

Theme Loading
Themes are loaded by the desktop shell at startup. The active theme can be changed through the Settings application or by modifying the configuration file.

bash
# Set the active theme
syro-config set theme "dark"

# List available themes
syro-config list themes
Theme Development
Best Practices
Consistent Colors: Use the semantic color names consistently

Accessibility: Ensure sufficient contrast ratios (WCAG 2.1 AA)

Scalability: Use relative sizes where possible

Fallbacks: Provide sensible defaults

Testing
Test themes in different conditions:

Bright and dim lighting

Different display types (LCD, OLED)

Various resolutions and DPI settings

With accessibility features enabled

Integration with GUI Toolkit
Themes are integrated with the syro-gui-toolkit through the Theme and ThemeManager structures. Widgets automatically use the active theme for rendering.

License
Themes are licensed under the same license as the Syro OS project (Apache-2.0 OR MIT).

text

## `desktop/themes/default/theme.toml`

```toml
# ============================================================
# Syro OS Default Theme
# ============================================================

[theme]
name = "Default"
variant = "light"
description = "Default Syro OS light theme"
author = "Syro OS Team"
version = "1.0.0"

# ============================================================
# Colors
# ============================================================

[colors]
# Primary colors
primary = "#2196F3"
secondary = "#757575"

# Base colors
background = "#FFFFFF"
foreground = "#212121"
border = "#E0E0E0"
shadow = "#00000040"

# Semantic colors
success = "#4CAF50"
warning = "#FF9800"
error = "#F44336"
info = "#2196F3"
link = "#1A73E8"

# Interaction states
hover_background = "#0000000C"
active_background = "#00000018"
selected_background = "#2196F330"
disabled_background = "#EEEEEE"
disabled_foreground = "#9E9E9E"

# Additional colors
accent = "#2196F3"
surface = "#FFFFFF"
surface_variant = "#F5F5F5"
on_surface = "#212121"
on_surface_variant = "#757575"

# ============================================================
# Fonts
# ============================================================

[fonts]
default = { family = "sans-serif", size = 12, bold = false, italic = false }
heading = { family = "sans-serif", size = 18, bold = true, italic = false }
monospace = { family = "monospace", size = 12, bold = false, italic = false }
ui = { family = "sans-serif", size = 12, bold = false, italic = false }

# ============================================================
# Sizes
# ============================================================

[sizes]
# Spacing
small = 4
medium = 8
large = 16
xl = 24
xxl = 32

# Borders
radius = 4
border_width = 1

# Controls
icon = 24
control_height = 36
control_padding = 8

# Panels
panel_size = 48
launcher_size = 400

# Windows
title_height = 28
min_window_width = 100
min_window_height = 100

# ============================================================
# Borders
# ============================================================

[borders]
default = { style = "solid", width = 1, color = "#CCCCCC", radius = 0 }
focus = { style = "solid", width = 2, color = "#2196F3", radius = 0 }
error = { style = "solid", width = 1, color = "#F44336", radius = 0 }
success = { style = "solid", width = 1, color = "#4CAF50", radius = 0 }
warning = { style = "solid", width = 1, color = "#FF9800", radius = 0 }
info = { style = "solid", width = 1, color = "#2196F3", radius = 0 }
rounded = { style = "solid", width = 1, color = "#CCCCCC", radius = 4 }

# ============================================================
# Shadows
# ============================================================

[shadows]
small = { offset_x = 0, offset_y = 1, blur = 3, spread = 0, color = "#00000020" }
medium = { offset_x = 0, offset_y = 4, blur = 6, spread = 0, color = "#00000040" }
large = { offset_x = 0, offset_y = 8, blur = 16, spread = 0, color = "#00000060" }
xl = { offset_x = 0, offset_y = 16, blur = 24, spread = 0, color = "#00000080" }

# ============================================================
# Icons
# ============================================================

[icons]
theme = "default"
size = 24
color = "foreground"
accent_color = "primary"

# ============================================================
# Cursors
# ============================================================

[cursors]
theme = "default"
size = 24
color = "foreground"

# ============================================================
# Window Decorations
# ============================================================

[window]
background = "#FFFFFF"
border = "#CCCCCC"
border_width = 1
title_color = "#212121"
title_active = "#2196F3"
title_inactive = "#9E9E9E"
button_hover = "#0000000C"
button_pressed = "#00000018"
button_close_hover = "#F44336"
shadow = "medium"

# ============================================================
# Panel
# ============================================================

[panel]
background = "#FFFFFF"
foreground = "#212121"
border = "#E0E0E0"
shadow = "small"
button_hover = "#0000000C"
button_pressed = "#00000018"
tray_icon_size = 16
clock_font = "ui"
clock_color = "foreground"

# ============================================================
# Launcher
# ============================================================

[launcher]
background = "#FFFFFF"
foreground = "#212121"
border = "#E0E0E0"
shadow = "large"
search_background = "#F5F5F5"
search_foreground = "#212121"
search_border = "#E0E0E0"
item_hover = "#0000000C"
item_selected = "#2196F330"
category_color = "#757575"
scrollbar_color = "#CCCCCC"

# ============================================================
# Desktop
# ============================================================

[desktop]
background = "#0A1628"
text_color = "#FFFFFF"
icon_color = "#FFFFFF"
icon_hover = "#00000018"
shadow = "large"

# ============================================================
# Notifications
# ============================================================

[notifications]
background = "#FFFFFF"
foreground = "#212121"
border = "#E0E0E0"
shadow = "medium"
title_font = "heading"
message_font = "default"
icon_size = 24
padding = 16
border_radius = 8

# ============================================================
# Dialogs
# ============================================================

[dialogs]
background = "#FFFFFF"
foreground = "#212121"
border = "#E0E0E0"
shadow = "large"
title_font = "heading"
title_color = "#212121"
content_font = "default"
content_color = "#424242"
button_primary = "primary"
button_secondary = "secondary"

# ============================================================
# Menus
# ============================================================

[menus]
background = "#FFFFFF"
foreground = "#212121"
border = "#E0E0E0"
shadow = "medium"
item_hover = "#0000000C"
item_pressed = "#00000018"
item_selected = "#2196F330"
separator_color = "#E0E0E0"
padding = 8

# ============================================================
# Scrollbars
# ============================================================

[scrollbars]
width = 12
track_color = "#F5F5F5"
thumb_color = "#CCCCCC"
thumb_hover = "#AAAAAA"
thumb_pressed = "#888888"
radius = 6

# ============================================================
# Tooltips
# ============================================================

[tooltips]
background = "#424242"
foreground = "#FFFFFF"
shadow = "small"
padding = 8
border_radius = 4
font = "default"