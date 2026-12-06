# rustcord

Lightweight, native **Discord** desktop client (`VRonGitHub/RustCord`) written in **Rust** with `egui`—no Electron, no bundled browser engine, staying at or under **~100 MB RAM** in everyday use while supporting custom themes and **Rencord** extensions.

<p align="center">
  
  <img width="510" height="602" alt="image" src="https://github.com/user-attachments/assets/b8c7ad6d-9ac1-4476-a41c-fa8534d3a31a" />

<img width="1280" height="720" alt="images1" src="https://github.com/user-attachments/assets/cc5c2f00-364e-4c85-99cb-c7099c01674a" />
<img width="1280" height="720" alt="images2" src="https://github.com/user-attachments/assets/46f9cef8-f69b-4fe7-b7b8-c6c317947485" />


## Native Rust Architecture & Memory Budget

- **~100 MB RAM Footprint:** Starts instantly and stays lean even in media-heavy GIF/video channels.
- **Zero Electron Bloat:** Direct native rendering via `egui` across Windows, Linux, and macOS.
- **Rencord & Themes:** Drop-in theme switching, emoji/GIF pickers, profile popouts, and context menus.

<p align="center">
<img width="745" height="690" alt="images3" src="https://github.com/user-attachments/assets/4cd7263c-77f1-4a7b-b931-6f36d7ac2831" />
<img width="520" height="495" alt="images4" src="https://github.com/user-attachments/assets/6d7ecf3e-e4d7-4085-b722-2352ee2e5814" />
<img width="325" height="430" alt="images5" src="https://github.com/user-attachments/assets/b2d3e6f6-8b4d-4df5-a1fb-96a7b6177a78" />
<img width="245" height="550" alt="images6" src="https://github.com/user-attachments/assets/80dd9aec-1241-43d8-84ba-6c4b019c87ea" />


## Running the Memory Budget Guard (Rust)

```bash
cargo run --release -- --peak-mb 96 --theme midnight
```

<p align="center">
<img width="1200" height="675" alt="image" src="https://github.com/user-attachments/assets/acc674dd-718f-4b97-995b-1986041b589e" />
