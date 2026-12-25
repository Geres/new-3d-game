# Попіл і Присяга

Тактична RPG від третьої особи: прикордонна капітанка Ярина Гарт збирає військо й б'ється в покрокових боях на гексах. Код на Rust, рушій Godot 4.7.

- **Windows:** [PopilIPrysiaha-Windows.zip](https://github.com/Geres/new-3d-game/releases/download/latest/PopilIPrysiaha-Windows.zip): розпакуйте й запустіть PopilIPrysiaha.exe. Файл popil.dll має лежати поруч.
- **Steam Deck:** у режимі робочого стола завантажте [Install-PopilIPrysiaha.desktop](https://github.com/Geres/new-3d-game/releases/download/latest/Install-PopilIPrysiaha.desktop) і двічі натисніть на файл.

Код гри лежить у `rust/src/`, таблиці загонів, боїв, речей і земель у `rust/data/`, сцена, моделі й шейдери у `game/`. Збирає гру GitHub Actions.

Зібрати вручну: `cargo build --release` у `rust/`, покласти `popil.dll` або `libpopil.so` у `game/bin/`, відкрити `game/` у Godot 4.7.

 Джерела моделей, звуків і шрифтів: [CREDITS.md](CREDITS.md).
