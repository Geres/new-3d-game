# Джерела

Моделі, текстури, звуки й музика мають ліцензію CC0 1.0 (суспільне надбання). Шрифти мають ліцензію SIL OFL 1.1.

| Що | Автор | Звідки взято файли |
|---|---|---|
| Персонажі: Modular Character Outfits – Fantasy, Universal Base Characters | Quaternius (quaternius.com) | github.com/kirbycope/godot-npc-village (видання Source, файл ліцензії в наборі: CC0) |
| Бойові рухи (лук, самостріл, праща, кидки, удари за зброєю, захист, відсахи, смерті, перемога), гнучкі лук і самостріл | власні, будує код (rust/src/moves.rs) | — |
| Анімації: Universal Animation Library 1 і 2 | Quaternius | github.com/kirbycope/godot-npc-village |
| Природа: Stylized Nature MegaKit | Quaternius | github.com/series-ai/jam-ready-assets |
| Речі: Fantasy Props MegaKit | Quaternius | github.com/series-ai/jam-ready-assets |
| Кіт Кеп: модель, хутро й рухи | власна робота проєкту | art/cat.py |
| Вовк, лис, пес і тур: Ultimate Animated Animals | Quaternius | github.com/series-ai/jam-ready-assets |
| Жаби: Ultimate Monsters | Quaternius | github.com/mlflabs/brain |
| Павуки, змії, оси: Easy Enemy Pack | Quaternius | github.com/trebeljahr/quaternius-showcase |
| Сокири, молоти, меч, ніж, лук: Medieval Weapons Pack | Quaternius | github.com/trebeljahr/quaternius-showcase |
| Основа живих дерев («Forest Monster») | OpenGameArt.org, CC0 | github.com/oosawak/cc0-monsters |
| Грифон, виверна, дракони, гідра, фенікс, мамут, шаблезуб, духовий олень, кам'яний ґолем, перевертень, сніголюд, страховисько | Grab3D (grab3d.com/models/creatures), CC0 | github.com/oosawak/cc0-monsters |
| Єдиноріг, довгий змій (загони ельфів і орків) | Grab3D (grab3d.com/models/creatures), CC0; спрощено програмою | github.com/oosawak/cc0-monsters |
| Чоловіче вбрання мисливця: Modular Character Outfits - Fantasy | Quaternius, CC0 | github.com/Mesh2Motion/mesh2motion-assets |
| Тіла без одягу: Universal Base Characters | Quaternius, CC0 | github.com/kirbycope/godot-3d-player-controller-v2 |
| Будинки: Medieval Village MegaKit | Quaternius | github.com/J-Ponzo/gltf-medieval-village-megakit |
| Кінь: Horse Rigged All Gaits | fdoss001 (blendswap.com/blend/28627) | github.com/DeivityAndrade/ultimo-feudo |
| Звуки: RPG Audio, Impact Sounds, Interface Sounds, UI Audio | Kenney (kenney.nl) | github.com/series-ai/jam-ready-assets |
| Частина піктограм: Board Game Icons | Kenney (kenney.nl) | github.com/series-ai/jam-ready-assets |
| Музика з OpenGameArt.org | автори перелічені в `game/assets/music/LICENSE.txt` | гра «Звитяга: Шлях Героя» |
| Шрифти Alegreya, Alegreya Sans | Juan Pablo del Peral, Huerta Tipográfica | github.com/google/fonts (OFL 1.1, `game/assets/fonts/OFL.txt`) |

Піктограми речей, заклять і вмінь, що з'явилися у версії 1.5, намальовано для цієї гри. Лук, спис, алебарда, коса, посох, сідло, скирти, камені мандрів, портали, ліхтарі, намети, лінзи й промені, дзвони, криниці, святилища, пальми, кактуси, скляні кристали, вогняні чаші, збруя й попони, хутро, кора й гілля живих дерев, ґолеми та духи стихій, рухи крилатих і чотирилапих істот, крига, рельєф, вода, птахи, метелики, листя, світлячки, ліхтарні стовпи, світло вікон, дим і візуальні ефекти створено кодом гри.

Видовища бою (хвилі, промені, тріщини, опалини, паморозь, кола рун, сліди зброї, блискавки) створено кодом гри: `rust/src/fx.rs` і шейдери `game/shaders/fx_*`. Оздоба довкола поля бою складена з моделей, перелічених вище.

Заставку, картини завантаження, логотип і обкладинки для Steam намальовано для цієї гри програмою `art/poster.py` із моделей, перелічених вище.

Голови, волосся, шкіру й вбрання чотирьох героїв та обличчя мешканців намальовано й змодельовано для цієї гри програмами `art/heads.py`, `art/hairs.py`, `art/cloth.py`; форма голів і крій одягу виросли з наборів Quaternius (CC0), їхні початкові карти лежать у `art/base`.

Картинки вмінь, заклять, класів, гілок, будівель застави, дій загонів, супутників і помічників, кнопок бою, медалей, досягнень і рун намальовано програмою `art/skills.py` зі знімків самих моделей гри, перелічених вище; книга, пісочний годинник, рунні камені та ободи медалей намальовані нею з нуля, а карбовані знаки (`e:` у програмі) виліплено з піктограм гри, частина яких із набору Board Game Icons (Kenney, CC0).

Народи (`game/assets/races`): голови ельфів, гномів, орків, гоблінів, огрів, тролів, демонів, мертвих і небожителів виліплено програмою `art/folk.py` на основі голів Quaternius (CC0); кістяки, роги, вінці, крила, зброю, щити й лати пораховано з нуля програмою `art/gear.py`, павуків, слона, вовка, барана, щура, лева, сову, коня-кістяка, кістяного дракона, кротохід, твердиню, хату, жука й трон програмою `art/beasts.py`, парового голема, Матір Пущі, дубового старійшину, бика й вежника програмою `art/frames.py` (спільна бібліотека форм `art/sdf.py`). Вибілені карти одягу `T_*_Pale.jpg` пораховано програмою `art/pale.py` з карт Quaternius (CC0). Усе це власна робота проєкту, CC0 1.0.

Матеріали вікон, карток, кнопок, повідомлень і підказок (`game/assets/ui`) намальовано з нуля програмою `art/windows.py`.

Небо, хмари, зорі, місяць, дощ, сніг, пил і туман намальовано шейдерами гри; шум для хмар `game/assets/sky/clouds.png` і грім `game/assets/sfx/thunder.ogg` пораховано програмою `art/sky.py` без чужих матеріалів (CC0).

Поверхні землі, води, скель, кори, листя, трави, стін, дахів і полотна наметів намальовано програмами `art/ground.py` та `art/world.py`; розкладка стін лишилась від набору Medieval Village MegaKit (Quaternius, CC0).
Купки листя для крон і кущів (`Crown.png`), трава, квіти й очерет (`Turf.png`) намальовано програмою `art/flora.py`; власна робота, без чужих матеріалів.

Будівлі, пам'ятники, скелі й речі восьми рас, Соляного Берега, Затопленої Столиці й Попільного Моря створено кодом гри з нуля (`rust/src/monument.rs` і `rust/src/monument/`, шейдери `mon`, `mon_leaf`); поверхні беруть уже перелічені текстури каменю, кори, мурів, черепиці й полотна.

## Бібліотеки коду

- [godot-rust/gdext](https://github.com/godot-rust/gdext) (MPL-2.0): зв'язок коду на Rust із Godot.
- [serde, serde_json](https://serde.rs) та [indexmap](https://github.com/indexmap-rs/indexmap) (MIT / Apache-2.0): таблиці даних і збереження.

Звуки світу й бою (`loop_*`, `step_*`, `hoof_*`, `v_*`, `s_*`, `heavy*`, `whoosh*`, `xbow*`, `bowshot*`, `clank*` у `game/assets/sfx/`): власна робота, пораховані програмою `art/sounds.py` без чужих записів, CC0 1.0.

Муркотіння `game/assets/sfx/purr.ogg`, усе вбрання звірів (`rust/src/kit.rs`) і кістяний кінь (`rust/src/bones.rs`): власна робота, зроблені кодом, без чужих моделей і записів, CC0 1.0.

Знаки завдань `game/assets/icons/q_*.png` намальовано програмою `art/signs.py`: власна робота, CC0 1.0.

Форми нових земель (дерева-велетні, гриби, мости, руїни, кораблі: `rust/src/growth.rs`, `forge.rs`) і їхні шейдери зроблено кодом цієї гри, без чужих моделей.

## Голоси

**Built with Fish Audio.** Репліки персонажів (`game/assets/voice/`) озвучено моделлю Drama 3 (Fish Audio, https://huggingface.co/fishaudio/drama-3) за Fish Audio Community License: вільно для некомерційних проєктів і для комерційних із річним доходом до 500 тис. доларів США, з позначкою «Built with Fish Audio». Модель запущено локально в audio.cpp (https://github.com/0xShug0/audio.cpp), файл моделі: https://huggingface.co/Jmica/Drama-3-GGUF.

Усі голоси синтетичні: модель створила їх за текстовими описами, зразок голосу Мишка зроблено в Supertonic 3. Голосів справжніх людей не копійовано.

## Вступні ролики

`game/assets/film/intro1..3.ogv` намальовано власним кодом (силуети, краєвиди й рух без ігрового рушія, бібліотека skia-python). Голос оповідача: Drama 3, як і решта голосів. Музика й звуки: ті самі вільні записи CC0, що й у грі, їхні джерела вказано вище.
