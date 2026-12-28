# Для розробки

`dev/setup.sh` готує машину, `dev/build.sh` збирає, `dev/check.sh saves` перевіряє, `dev/shot.sh` знімає.

- Код лише на Rust (gdext 0.5, Godot 4.7). Стан гри: `g()/gm()`, бій `b()/bm()`, світ `w()/wm()`, гравець `p()/pm()`, налаштування `cfg()`. Не тримай позичання, коли береш змінне; не тримай жодного через `.await`.
- Таблиці в `rust/data/*.json` вшиті у бібліотеку, після зміни збирай наново. Шейдери в `game/shaders`, картинки в `game/assets`, програми, що їх малюють, в `art/`.
- Пам'ятники й будівлі рас: `rust/src/monument/` (`kit.rs` верстат форм, далі файл на расу). `dev/check.sh mons` перевіряє всі види, `MONS=el,dk_m1 dev/shot.sh mons` знімає кожен вид (`out/s_m_<вид>.jpg`) і вуличку раси (`out/s_m_<раса>_street_a..c.jpg`).
- Нові картинки: покласти, `godot --headless --path game --import`, `python3 art/imports.py`, ще раз імпорт, файли `.import` і `.uid` у коміт.
- Моделі, текстури, звуки: лише власні або CC0, джерело в CREDITS.md. Нічого з King's Bounty. Без некромантії. Усі тексти українською.
- Головна платформа Steam Deck, 1280×800: кожна дорога річ має зважати на `cfg().quality` (0 швидка, 1 збалансована, 2 висока), `cfg().shadows`, `cfg().tex`.
- Не чіпай `set_directional_shadow_atlas_size` та якість тіней щокадру: пам'ять тече.
