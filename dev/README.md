# Для розробки

`dev/setup.sh` готує машину, `dev/build.sh` збирає, `dev/check.sh saves` перевіряє, `dev/shot.sh` знімає.

- Код лише на Rust (gdext 0.5, Godot 4.7). Стан гри: `g()/gm()`, бій `b()/bm()`, світ `w()/wm()`, гравець `p()/pm()`, налаштування `cfg()`. Не тримай позичання, коли береш змінне; не тримай жодного через `.await`.
- Таблиці в `rust/data/*.json` вшиті у бібліотеку, після зміни збирай наново. Шейдери в `game/shaders`, картинки в `game/assets`, програми, що їх малюють, в `art/`.
- Пам'ятники й будівлі рас: `rust/src/monument/` (`kit.rs` верстат форм, далі файл на расу). `dev/check.sh mons` перевіряє всі види, `MONS=el,dk_m1 dev/shot.sh mons` знімає кожен вид (`out/s_m_<вид>.jpg`) і вуличку раси (`out/s_m_<раса>_street_a..c.jpg`).
- Нові картинки: покласти, `godot --headless --path game --import`, `python3 art/imports.py`, ще раз імпорт, файли `.import` і `.uid` у коміт.
- Моделі, текстури, звуки: лише власні або CC0, джерело в CREDITS.md. Нічого з King's Bounty. Без некромантії. Усі тексти українською.
- Головна платформа Steam Deck, 1280×800: кожна дорога річ має зважати на `cfg().quality` (0 швидка, 1 збалансована, 2 висока), `cfg().shadows`, `cfg().tex`.
- Не чіпай `set_directional_shadow_atlas_size` та якість тіней щокадру: пам'ять тече.

## Велика історія

- Текст кампанії лежить у `dev/tale/*.txt` (по файлу на землю, `fin_*` і `last` це фінал, `scenes` сцени після боїв старих земель, `items` артефакти). `python3 dev/tale.py --balance шлях/SCRIPT.md` збирає з нього `tale.json`, бої в `battles.json`, речі в `items.json`, досвід старих земель і сценарій для озвучення. Файли json руками не правити: наступна збірка їх перепише. Без `--balance` старі бої лишаються, як є.
- Рядок розмови: `хто: репліка`. `hero` це герой, решта ключі з `NPC` або супутники. Рядки із зірочкою керують сценою: `*bell: 3`, `*card: текст на темному`, `*cam: far|wide|sky`, `*music:` (порожньо: тиша), `*wait: 2`, `*snd: horn`.
- Місце: `npcN`, `midN` (на шляху перед боєм N), `pocketN`, `camp`, `in`, `out`, `@бій` або числа. Після зміни рельєфу: `L=salt dev/check.sh tale_spots`, рядки `FIX` перенести в `dev/tale/places.json`.
- Перевірки: `tale` (дані сходяться), `tale_spots` (усе досяжне тоді, коли до нього дійшла історія), `L=salt,pale` або `L=fin` з `tale_play` (проходить усе від першого кроку до титрів), знімки `tale_look`.
- Рушій `rust/src/tale.rs`: `State.tale` номер кроку землі, `State.dawn` 0/1/2, `tale::changed(земля)` чи змінився її вигляд, `tale::healed()` чи світ уже живий, `tale::open`, `tale::hired(загін)`.
- Голос репліки: `game/assets/voice/<ключ>.ogg`, ключі в SCRIPT.md.
- Перші п'ять земель (768×768): коридори описано в `dev/old.py` (верстат `oldkit.py`), старі координати в `dev/old_lands.json`. `python3 dev/old.py --plan` пише `rust/data/lands/{home,city,snow,bog,sand}.json`, координати завдань у `world.json` і креслення в `out/`. Рельєф середини (`wild.heart`) лишається в `terrain.rs`.
- Обличчя земель у фіналі: `python3 dev/faces.py` пише `rust/data/faces.json`; знімки `DAWN=1 V=home dev/shot.sh vista` (1 правда відкрита, 2 після кінця).
- Прохідність: `L=home dev/check.sh roads` обходить усе від брами й проводить героїню головною дорогою.

## Нові землі
- `python3 dev/lands.py [назви…] [--plan] [--vista]` складає `rust/data/lands/<id>.json` (11 земель); інструменти креслярні в `dev/landkit.py`. `--plan` малює план в `out/plan_<id>.png`, `--vista` готує точки знімків в `out/vista.json`.
- `V=salt shot vista` знімає лише названі землі. `L=salt,pale check roads` перевіряє досяжність усіх місць і проводить героїню від входу до виходу; `RUN=0` без ходьби, `EDGE=1` веде її впритул до країв (суворіше, ніж треба для випуску).

## Швидкі шляхи (січень 2027)
- Вікна: `LOOK=назва dev/shot.sh looks` знімає без світу, ~2 хв локально. `WORLD=1` повертає світ.
- Код для Windows без випуску: `dev/remote.sh win` → `out/popil.dll`, ~3 хв.
- Світ і бої на ПК власника: `C:\Games\NewGame\Znimky` (сценарій у `dist/znimky`). Покласти `nove/popil.dll` і `zavdannia.txt`, чекати `hotovo.txt`, знімки в `znimky/`.
- iPhone: `[проба]` у назві коміту збирає без публікації. Збирати лише на прохання власника.
