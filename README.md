# Попіл і Присяга

Тактична RPG від третьої особи: обрана капітанка застави збирає військо й б'ється в покрокових боях на гексах. Чотири героїні, шість земель (відкриті мають 1024 на 1024 м), завершений сюжет із п'яти частин, власна застава з сімома будівлями, п'ятеро супутників, дерево вмінь, 11 заклять, 80 загонів для найму з двома гілками гвардії, 11 наборів артефактів, три рівні складності, бестіарій, досягнення й медалі, порадник із підказками, автобій і швидкість бою ×1, ×2, ×4. Код на Rust, рушій Godot 4.7.

- **Windows:** [PopilIPrysiaha-Windows.zip](https://github.com/Geres/new-3d-game/releases/download/latest/PopilIPrysiaha-Windows.zip): розпакуйте всю теку й запустіть PopilIPrysiaha.exe. Далі оновлюйте файлом Onovyty-hru.cmd: він завантажує лише змінені розділи.
- **Steam Deck:** у режимі робочого стола завантажте [Install-PopilIPrysiaha.desktop](https://github.com/Geres/new-3d-game/releases/download/latest/Install-PopilIPrysiaha.desktop) і двічі натисніть на файл.

Гра складається з відкритих розділів: `data` (таблиці), `music`, `sounds`, `packs` (моделі), `mods` (власні зміни гравця). Як щось змінити, написано в [dist/CHYTAI.txt](dist/CHYTAI.txt). Розкладає збірку на розділи `dist/build.sh`.

Код гри лежить у `rust/src/`, таблиці загонів, боїв, речей і земель у `rust/data/`, сцена, моделі й шейдери у `game/`. Збирає гру GitHub Actions.

Зібрати вручну: `cargo build --release` у `rust/`, покласти `popil.dll` або `libpopil.so` у `game/bin/`, відкрити `game/` у Godot 4.7.

 Джерела моделей, звуків і шрифтів: [CREDITS.md](CREDITS.md).
