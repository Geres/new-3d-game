//! Сюжет: розмови, завдання, вибори, нагороди за бої.
use crate::battle::Outcome;
use crate::db::{self, Id, Map, db, item};
use crate::g::{self, Squad, Squads, changed, found, g, gm, toast, won};
use crate::game::{SIEGE, fight, go_land, spend};
use crate::player::{p, pm, save_soft};
use crate::screens::{self, compare, recruit, say, shop, talk};
use crate::terrain::Land;
use crate::world::{Act, Use, w, wm};
use crate::{bog, far, rt, snd};
use godot::prelude::*;

/// Портали, що чекали на рішення гравця, спалахують.
fn open_portals() {
    for n in w().root.get_children().iter_shared() {
        if let Some(s) = n.get_node_or_null("Swirl") {
            s.cast::<Node3D>().set_visible(true);
        }
    }
}

pub async fn interact(u: Use) {
    match u.act {
        Act::Elder => elder().await,
        Act::Recruiter => {
            if g().stage == 0 {
                say("Богдан Кремінь", "Капітанко! Живі... Люди готові стати під твій стяг. Лідерство рахуй на кожен загін: що сильніший воїн, то менше їх за тобою піде.").await;
            }
            recruit("Вербувальник Богдан Кремінь", &db().u.recruits).await;
            save_soft();
        }
        Act::Seller => {
            let t = if g().chest { "Знайшла скриню? То ж казали правду! Ось крам, вибирай." } else { "Кажуть, під червоним деревом на заході заставники ховали скриню. А доки не знайшла, глянь, що є в мене." };
            talk("Оляна", t, &["Показуй"]).await;
            shop("Оляна", "olana").await;
            save_soft();
        }
        Act::Pylyp => pylyp().await,
        Act::Horytsvita => horytsvita().await,
        Act::Odarka => odarka().await,
        Act::Hamlet(i) => hamlet(i).await,
        Act::Shrine(i) => {
            if let Some((p, k, v)) = far::bless(i) {
                let key = far::poi_key(w().land, i);
                {
                    let mut s = gm();
                    *s.extra.entry(k).or_insert(0) += v;
                    s.found.push(key);
                }
                g::sync();
                wm().drop_glow(key);
                snd::play("magic", 1.0);
                changed();
                say(&p.name, &format!("{} {} +{v} назавжди.", p.text, db().i.stat_names[&k])).await;
                g::add_xp(60);
                spend().await;
                save_soft();
            }
        }
        Act::Well(i) => {
            let key = far::poi_key(w().land, i);
            let day = g().day;
            if g().nights.get(&key).copied().unwrap_or(0) == day {
                toast("Сьогодні тут уже набрано. Приходь завтра");
            } else {
                {
                    let mut s = gm();
                    s.nights.insert(key, day);
                    s.herbs += 2;
                }
                snd::play("cloth", 0.8);
                toast(format!("Трави й чиста вода: +6 мани в наступному бою (трав {})", g().herbs));
                changed();
                save_soft();
            }
        }
        Act::Bell(i) => {
            bog::strike(i);
            save_soft();
        }
        Act::Tune => bog::sing().await,
        Act::Side(i) => side(i).await,
        Act::Spot(i, k) => spot(i, k).await,
        Act::Camp => camp().await,
        Act::Drill => drill().await,
        Act::Lens(k) => {
            wm().turn_lens(k);
            save_soft();
        }
        Act::Gate(to) => {
            if to == "crypt" && g().city < 3 {
                say(&g::hero_name(), "Двері під каплицею тримає туман. Спершу треба звільнити браму й сходи.").await;
            } else {
                go_land(to).await;
            }
        }
        Act::Sign(t, x) => {
            snd::play("page", 1.0);
            say(t, x).await;
        }
        Act::Box { key, gold, items, node, .. } => {
            snd::play("chest", 0.9);
            wm().open_chest(&node, false);
            wm().drop_glow(key);
            gm().found.push(key);
            rt::sleep(0.9).await;
            snd::play("coins", 1.0);
            let gold = lucky(gold);
            gm().gold += gold;
            let mut names = vec![];
            for i in items {
                // «#» — сувій із закляттям
                if let Some(s) = i.strip_prefix('#') {
                    let lv = g::teach(s.into());
                    if lv == 0 {
                        gm().gold += 200;
                    }
                    names.push(if lv == 0 { "сувій, який ти вже знаєш (200 золота)".into() } else { format!("сувій «{}», рівень {}", db::spell(s).name, "I".repeat(lv as usize)) });
                    continue;
                }
                g::gain(i);
                let it = item(&i);
                names.push(format!("{} ({}, {})", it.name, db().i.slots[&it.slot].to_lowercase(), db::stat_text(&it.stats)));
            }
            say("Скриня", &format!("{gold} золота. Речі: {}. Вдягни їх у вікні спорядження.", names.join("; "))).await;
            save_soft();
        }
        Act::Chest => {
            snd::play("chest", 0.9);
            let n = w().chest.clone().unwrap();
            wm().open_chest(&n, false);
            gm().chest = true;
            rt::sleep(0.9).await;
            snd::play("coins", 1.0);
            {
                let mut s = gm();
                s.gold += 300;
                let f = s.spells.get_mut("fire").unwrap();
                *f = (*f).max(2);
            }
            changed();
            say("Скриня заставників", "300 золота і сувій. Закляття «Вогняна стріла» тепер рівня II.").await;
            save_soft();
        }
        Act::Find(k, kind) => find(k, kind).await,
        Act::Stone(k) => {
            let n = k as i32 + w().def.stone_base;
            if g().stones.contains(&n) {
                screens::map().await;
            } else {
                gm().stones.push(n);
                wm().light_stone(k);
                snd::play("magic", 1.0);
                toast(format!("Камінь мандрів прокинувся: {}", w().def.stones[k].name));
                save_soft();
            }
        }
    }
}

/// Золото знахідок із «Шукачкою скарбів».
fn lucky(n: i32) -> i32 {
    (n as f32 * (1.0 + g::skp("d_find"))).round() as i32
}
async fn find(k: usize, kind: Id) {
    wm().take_find(k);
    let key = format!("{}{k}", w().def.pref);
    gm().found.push(Id::new(&key));
    match kind.s() {
        "sack" => {
            let n = lucky(12 + (k as i32 * 7) % 19);
            gm().gold += n;
            snd::play("coins", 0.8);
            toast(format!("Знайдено: {n} золота"));
        }
        "herb" => {
            gm().herbs += 1;
            snd::play("cloth", 0.7);
            toast(format!("Цілющі трави: +3 мани в наступному бою (є {})", g().herbs));
        }
        "note" => {
            snd::play("page", 1.0);
            let t = &db().notes[g().notes.len() % db().notes.len()];
            gm().notes.push(t.0.clone());
            say(&t.0, &t.1).await;
            toast("Досвід +10");
            g::add_xp(10);
            spend().await;
        }
        _ => {
            snd::play("page", 1.0);
            gm().pages += 1;
            let n = g().pages;
            if n < 3 {
                toast(format!("Сторінка закляття: {n} із 3"));
            } else {
                let can: Vec<Id> = g().spells.iter().filter(|q| *q.1 < 3).map(|q| *q.0).collect();
                gm().pages = 0;
                if can.is_empty() {
                    gm().gold += 60;
                    toast("Сторінки продано за 60 золота");
                } else {
                    let l: Vec<String> = can.iter().map(|q| format!("{}: рівень {}", db::spell(q).name, "I".repeat(g().spells[q] as usize + 1))).collect();
                    let l: Vec<&str> = l.iter().map(|x| x.as_str()).collect();
                    let i = talk("Три сторінки складено", "Записів досить, щоб посилити одне закляття. Яке?", &l).await;
                    *gm().spells.get_mut(&can[i]).unwrap() += 1;
                    snd::play("magic", 1.0);
                }
            }
        }
    }
    changed();
    save_soft();
}

async fn drill() {
    let who = "Зоряна";
    if talk(who, "Хочеш спробувати стрій без крові? У дворі стоять опудала, а військо для вправ я дам своє.", &["До навчального двору", "Іншим разом"]).await != 0 || !compare("drill".into()).await {
        return;
    }
    p().store();
    if !fight("drill".into()).await.win {
        say(who, "Опудала перемогли. Нікому не скажу. Спробуй ще.").await;
        return;
    }
    if found("drill") {
        talk(who, "Рука твердішає. Приходь, коли схочеш.", &["Бувай"]).await;
        return;
    }
    gm().found.push("drill".into());
    gm().gold += 60;
    g::add_xp(30);
    say(who, "Добре! Тримай 60 золота і пораду: ховай стрільців за перешкодами, а ворожих виманюй на відкрите.").await;
    spend().await;
    save_soft();
}

/// Меню торговця: найм, крам, прощання.
async fn trade(who: &str, line: &str, army: &str, ids: &'static [Id], key: &'static str) {
    loop {
        match talk(who, line, &["Найняти військо", "Подивитися крам", "Бувай"]).await {
            0 => recruit(army, ids).await,
            1 => shop(who, key).await,
            _ => break,
        }
    }
    save_soft();
}

async fn pylyp() {
    let who = "Пилип-ліхтарник";
    let st = g().city;
    if st < 2 {
        say(who, "Жива? Дай руку... тепла. Вибач, капітанко, тут треба перевіряти.").await;
        let a = talk(who, "Коли вогонь ішов на місто, Пані Сутінь зіткала туман, щоб нас сховати. Вогонь минув, а туман лишився, і люди в ньому розтанули. Я запалюю ліхтарі, вона гасить. Допоможеш?", &["Розкажи, з чого почати.", "Ліхтарями туман не проженеш."]).await;
        let head = if a == 0 { "Звільни" } else { "Твоя правда. Тому й треба Ліхтар сходу, він у підземеллі під каплицею. Але спершу звільни" };
        say(who, &format!("{head} Південну браму та Сходи ткачів. Ткалі стріляють згори, тож шукай другі сходи збоку. Я маю людей і крам.")).await;
        gm().city = 2;
        toast("Нове завдання: Ліхтар Сутіні");
        snd::play("page", 1.0);
        changed();
    } else if st == 5 {
        say(who, "Світає. Я вже й забув, якого воно кольору.").await;
        let a = talk(who, "Її веретено ще тепле. Його можна зламати, щоб туман не повернувся ніколи. Або забрати із собою й навчитися ткати самій. Вирішуй.", &["Зламати веретено (шлях Сили)", "Забрати веретено (шлях Майстерності)"]).await;
        if a == 0 {
            step("power");
            gm().atk += 2;
            say(who, "Тріснуло, як суха гілка. Атака +2.").await;
        } else {
            step("mastery");
            gm().magic += 2;
            gm().mana_max += 4;
            say(who, "Тримай його подалі від вікон. Магія +2, мана +4.").await;
        }
        gm().city = 6;
        snd::play("ok", 1.0);
        open_portals();
        changed();
        save_soft();
        say("Кінець другої частини", "Сутінь дихає вільно. А на верхній площі, де стояла Пані, холодом віє з нового порталу: він веде в гори.").await;
    }
    let line = if g().city < 6 { "Чим допомогти?" } else { "Гарного ранку, капітанко." };
    trade(who, line, "Військо Пилипа-ліхтарника", &db().u.recruits_city, "pylyp").await;
}
/// Рішення на шляху: дає постійну прибавку й очко вмінь для війська.
fn step(path: &str) {
    {
        let mut s = gm();
        *s.paths.entry(path.into()).or_insert(0) += 1;
        s.points += 1;
    }
    g::sync();
    let q = g::PATHS.iter().find(|q| q.0 == path).unwrap();
    toast(format!("Шлях «{}»: {} +{}, і ще одне очко вмінь", db().m.paths[path].name, db().i.stat_names[q.1].to_lowercase(), q.2));
}

// ---------- побічні завдання ----------
async fn side(i: usize) {
    let d = &db().side[i];
    let st = g::side_state(&d.id);
    if st == 0 {
        for t in &d.intro {
            say(&d.who, t).await;
        }
        if talk(&d.who, &d.ask, &["Допоможу", "Не зараз"]).await != 0 {
            return;
        }
        gm().side.insert(d.id, 1);
        wm().side_state();
        snd::play("page", 1.0);
        toast(format!("Нове завдання: {}", d.name));
        changed();
        save_soft();
        return;
    }
    if !g::side_ready(d) {
        let (a, b) = g::side_count(d);
        talk(&d.who, &if d.battle.is_some() { format!("{}. Я чекатиму тут.", d.goal) } else { format!("{}. Поки що {a} із {b}.", d.goal) }, &["Бувай"]).await;
        return;
    }
    let l: Vec<&str> = d.choices.iter().map(|c| c.label.as_str()).collect();
    let c = &d.choices[talk(&d.who, &d.done, &l).await];
    gm().side.insert(d.id, 2);
    step(&c.path);
    let mut got = vec![];
    if c.gold > 0 {
        gm().gold += c.gold;
        got.push(format!("{} золота", c.gold));
    }
    for (k, v) in &c.stat {
        *gm().extra.entry(*k).or_insert(0) += v;
    }
    if !c.stat.is_empty() {
        got.push(db::stat_text(&c.stat));
    }
    if c.hp > 0 {
        *gm().extra.entry("hp".into()).or_insert(0) += c.hp;
        got.push(format!("здоров'я героїні +{}", c.hp));
    }
    if let Some(i) = c.item {
        g::gain(i);
        got.push(format!("{} ({})", item(&i).name, db::stat_text(&item(&i).stats)));
    }
    if let Some(s) = c.spell {
        let lv = g::teach(s);
        if lv == 0 {
            gm().gold += 200;
            got.push("200 золота за сувій, який ти вже знаєш".into());
        } else {
            got.push(format!("закляття «{}» рівня {}", db::spell(&s).name, "I".repeat(lv as usize)));
        }
    }
    if let Some((u, n)) = c.units {
        // приходять уже загартованими
        g::join(u, n, db::RANKS[1].1);
        got.push(format!("загін: {}, {n}", db::unit(&u).name.to_lowercase()));
    }
    g::sync();
    snd::play("ok", 1.0);
    changed();
    say(&d.who, &c.text).await;
    say("Завдання виконано", &format!("«{}». Нагорода: {}. Досвід +{}.", d.name, if got.is_empty() { "добра пам'ять".into() } else { got.join("; ") }, c.xp)).await;
    g::add_xp(c.xp);
    spend().await;
    save_soft();
}
async fn spot(i: usize, k: usize) {
    let d = &db().side[i];
    snd::play("cloth", 0.8);
    wm().take_spot(i, k);
    gm().found.push(Id::new(&format!("{}_{k}", d.id)));
    say(&d.name, &d.spots[k].text).await;
    let (a, b) = g::side_count(d);
    toast(if a >= b { format!("{}: усе зібрано. Повернися: {}", d.name, d.who) } else { format!("{}: {a} із {b}", d.name) });
    changed();
    save_soft();
}

/// Далека оселя: найм і крам, якого більше ніде немає.
async fn hamlet(i: usize) {
    let p = &w().def.pois[i];
    let (who, line) = p.text.split_once('|').unwrap();
    let mut k = p.key.split('|');
    let (key, rec) = (k.next().unwrap(), k.next().unwrap());
    if !g().shops.contains_key(key) {
        // крам добирається під землю: що далі, то рідкісніший
        let (lo, hi) = match w().land {
            Land::Home => (0, 1),
            Land::City => (1, 2),
            _ => (2, 3),
        };
        let taken: Vec<Id> = g().shops.values().flatten().copied().chain(g().items.iter().copied()).collect();
        let mut l: Vec<Id> = db().i.items.iter().filter(|(id, it)| (lo..=hi).contains(&it.rar) && it.price > 60 && !taken.contains(id) && !["x_mire", "a_oath", "a_lamp"].contains(&id.s())).map(|q| *q.0).collect();
        let seed: usize = key.bytes().map(|b| b as usize).sum();
        let mut out = vec![];
        for n in 0..5usize {
            if l.is_empty() {
                break;
            }
            let at = (seed * 31 + n * 17) % l.len();
            out.push(l.remove(at));
        }
        gm().shops.insert(key.into(), out);
    }
    trade(who, line, &p.name, far::recruits(rec), key).await;
}

async fn odarka() {
    let who = "Одарка-перевізниця";
    let st = g().bog;
    if st < 2 {
        say(who, "Сухі чоботи. Отже, порталом. Вітаю на Гаті. Говори тихіше, вода чує.").await;
        let a = talk(who, "Дід Мочар стеріг цю драговину ще до князів. Щовечора йому дзвонили, щоб знав: люди вдома, усе гаразд. Дев'ять років тому дзвони замовкли. Він вирішив, що всі потонули, і пішов шукати.", &["І кого знаходить, того забирає?", "Чому замовкли дзвони?"]).await;
        let head = if a == 0 { "До себе. На дно. Він думає, що рятує." } else { "Бо дзвонар перший і пішов на дно. А мелодію знав лише він та камінь на сході." };
        say(who, &format!("{head} Звільни Стару гать і Павучий ліс, тоді стежка до дзвонів буде чиста. Люди в мене є, і такі, що квакають, теж.")).await;
        gm().bog = 2;
        toast("Нове завдання: Дзвони Драговини");
        snd::play("page", 1.0);
        changed();
    } else if st == 5 {
        say(who, "Вода сьогодні пішла вниз. На палець. Дід так зітхає.").await;
        let a = talk(who, "Серце в тебе. Можна повернути його в трясовину й дзвонити щовечора, як колись: Дід прокинеться й знову стерегтиме. Або лишити собі. Тоді стерегтимеш ти.", &["Повернути Серце й дзвонити (шлях Порядку)", "Лишити Серце собі (шлях Сили)"]).await;
        if a == 0 {
            step("order");
            *gm().extra.entry("lead".into()).or_insert(0) += 20;
            gm().items.retain(|i| *i != "x_mire");
            if let Some(k) = g::slot_of("x_mire") {
                g::put(k, None);
            }
            g::sync();
            g::join("treants".into(), 1, db::RANKS[2].1);
            say(who, "Чотири рази по чотири. Чуєш, як відлунює? Лідерство +20. І дивись, хто вийшов до тебе з води. Пущовик, ветеран. Дід дякує як уміє.").await;
        } else {
            step("power");
            {
                let mut s = gm();
                *s.extra.entry("atk".into()).or_insert(0) += 3;
                *s.extra.entry("hp".into()).or_insert(0) += 40;
            }
            g::sync();
            say(who, "Носи обережно. І щовечора кажи вголос, що ти вдома. Атака +3, здоров'я +40.").await;
        }
        gm().bog = 6;
        snd::play("ok", 1.0);
        changed();
        save_soft();
        say("Кінець четвертої частини", &format!("Драговина знову чує дзвони. Це версія {}, далі буде. Усі землі лишаються відкритими.", db::VERSION)).await;
    }
    let line = if g().bog < 6 { "Чим допомогти?" } else { "Слухай. Дзвонять." };
    trade(who, line, "Військо Драговини", &db().u.recruits_bog, "bog").await;
}

/// Маркітант у польовому таборі.
async fn camp() {
    loop {
        let c = g::heal_cost();
        let n: i32 = g().fallen.values().sum();
        let night = g::night();
        let t = if n > 0 { format!("Сідай до вогню, капітанко. Полеглих з останнього бою: {n}. За {c} золота поставлю їх на ноги.") } else { "Сідай до вогню, капітанко. Усі твої цілі, то й мені легше.".into() };
        let heal = if n > 0 { format!("Повернути полеглих ({c} зол.)") } else { "Лікувати нікого".into() };
        match talk("Маркітант", &t, &["Найняти військо", "Подивитися крам", &heal, if night { "Відпочити до ранку" } else { "Відпочити до ночі" }, "Бувай"]).await {
            0 => {
                let land = w().land;
                let l = match land {
                    Land::Snow => &db().u.recruits_snow,
                    Land::Bog => &db().u.recruits_bog,
                    _ => &db().u.recruits_camp,
                };
                recruit("Табір: військо", l).await;
            }
            1 => shop("Маркітант", "camp").await,
            2 if n == 0 => snd::play("error", 0.4),
            2 if g().gold < c => {
                snd::play("error", 0.6);
                toast("Замало золота");
            }
            2 => {
                g::heal();
                snd::play("ok", 1.0);
                toast("Полеглі знову в строю");
            }
            3 => {
                {
                    let mut s = gm();
                    if night {
                        if s.clock > 0.5 {
                            s.day += 1;
                        }
                        s.clock = 0.3;
                    } else {
                        s.clock = 0.86;
                    }
                }
                wm().daylight();
                snd::play("cloth", 1.0);
                toast(if night { "Ранок" } else { "Настала ніч" });
                break;
            }
            _ => break,
        }
    }
    save_soft();
}

async fn horytsvita() {
    let who = "Горицвіта";
    let st = g().snow;
    if st < 2 {
        say(who, "Із порталу? Тепла в тебе повні очі, отже, своя. Я Горицвіта, старша Зимівника. Того, що від нього лишилося.").await;
        let a = talk(who, "Князь Морозяр присягнув зберегти Кряж таким, як є. І зберіг: річку, ліс, пів села. Усе стоїть. Нічого не дихає.", &["Така присяга гірша за зламану.", "Де він?"]).await;
        let head = if a == 0 { "Я теж так кажу." } else { "У замку Білий Іклан, за крижаною брамою." };
        say(who, &format!("{head} Звільни перевал Хуг і замерзле озеро, тоді дістанемося обсерваторії. Її промені топили лід ще за моєї баби. У мене є люди, крам і звірі, яких ти внизу не бачила.")).await;
        gm().snow = 2;
        toast("Нове завдання: Крижана присяга");
        snd::play("page", 1.0);
        changed();
    } else if st == 5 {
        say(who, "Чуєш? Капає. Перша крапля за дев'ять зим.").await;
        let a = talk(who, "Трон ще стоїть. Його можна розтопити, і Кряж заживе, як жив, з бідою й весною. Або лишити шматок криги, щоб стеріг перевал за твоїм словом. Вирішуй.", &["Розтопити трон (шлях Порядку)", "Лишити крижану варту собі (шлях Анархії)"]).await;
        if a == 0 {
            step("order");
            gm().lead += 25;
            say(who, "Тоді хай тече. Лідерство +25.").await;
        } else {
            step("anarchy");
            gm().atk += 3;
            gm().def += 1;
            say(who, "Дивись, щоб вона не почала слухати когось іншого. Атака +3, захист +1.").await;
        }
        gm().snow = 6;
        snd::play("ok", 1.0);
        changed();
        save_soft();
        open_portals();
        say("Кінець третьої частини", "Кряж відтає. Талі води прорвали старий портал на краю Зимівника, зелений, як вода у ставку. За ним Тиха Драговина.").await;
    }
    let line = if g().snow < 6 { "Чим допомогти?" } else { "Весна йде, капітанко." };
    trade(who, line, "Військо Зимівника", &db().u.recruits_snow, "snow").await;
}

async fn elder() {
    let who = "Маркіян";
    let st = g().stage;
    match st {
        0 => {
            say(who, "Ярино? Ми бачили заграву над заставою і вже оплакали вас усіх.").await;
            let a = talk(who, "Попільники стоять на Старому хуторі, тримають міст через Вільшу й саму заставу. Якщо їх не спинити, до снігу від Вільшанки лишиться сажа.", &["Я присягала боронити ці землі.", "Спершу скажи, чим заплатите."]).await;
            if a == 0 {
                say(who, "Тоді бери людей у Богдана Кременя, він на майдані біля стійки зі зброєю. Почни з хутора на сході, там їх найменше.").await;
            } else {
                say(who, "Громада дасть усе, що має. Богдан Кремінь на майдані збирає охочих. Ось сотня наперед. Почни з хутора на сході.").await;
                gm().gold += 100;
            }
            gm().stage = 1;
            toast("Нове завдання: Присяга на попелі");
            snd::play("page", 1.0);
            changed();
        }
        1 | 2 => {
            talk(who, "Хутір на сході, міст на півночі, а за ним застава. Повертайся живою, капітанко.", &["Бувай"]).await;
        }
        3 => {
            say(who, "Дим над заставою розвіявся. Ти зробила те, на що ми вже й не сподівалися.").await;
            let a = talk(who, "Громада хоче, щоб ти склала присягу знову, на попелі застави, перед усіма. Або бери скарбницю й лишайся вільною. Що скажеш?", &["Скласти присягу (шлях Порядку)", "Взяти скарбницю, 400 золота (шлях Анархії)"]).await;
            if a == 0 {
                gm().choice = "order".into();
                step("order");
                gm().lead += 20;
                g::gain("a_oath".into());
                say(who, "Чуєте, люди? Сьома застава стоїть! Лідерство +20, і ось твій Присяжний знак.").await;
            } else {
                gm().choice = "anarchy".into();
                step("anarchy");
                gm().gold += 400;
                say(who, "Чесно. Вільна капітанка теж краще, ніж жодної.").await;
            }
            gm().stage = 4;
            snd::play("ok", 1.0);
            open_portals();
            changed();
            save_soft();
            say("Кінець першої частини", "За Сьомою заставою ожив портал. Кажуть, він веде до міста, якого вже немає на картах: до Сутіні.").await;
        }
        _ => {
            let t = if g().choice == "order" { "Вільшанка спить спокійно. Завдяки тобі." } else { "Скарбниця порожня, зате двері цілі. Дякую, капітанко." };
            talk(who, t, &["Бувай"]).await;
        }
    }
}

// ---------- бої ----------
fn back(id: &str) {
    let to = w().retreat(id, p().pos());
    pm().place(to);
}
/// Ярина перетнула межу бою.
pub async fn enter(id: Id) {
    if id == "c_lady" && g().city < 4 {
        say(&g::hero_name(), "Туман тут тримає, наче стіна. Без Ліхтаря сходу далі не пройти.").await;
        back(&id);
        return;
    }
    if id == "b_heart" && g().bog < 4 {
        say(&g::hero_name(), "Туман розступається й одразу змикається за спиною. Болото не пускає. Одарка казала про дзвони на сході.").await;
        back(&id);
        return;
    }
    if id == "s_wall" {
        if g().snow < 4 {
            say(&g::hero_name(), "Браму затисла крига завтовшки з воза. Мечем тут не впоратися. Горицвіта казала про промені.").await;
            back(&id);
        } else {
            assault().await;
        }
        return;
    }
    if !compare(id).await {
        back(&id);
        return;
    }
    p().store();
    loop {
        let r = fight(id).await;
        if r.win {
            reward(id, &r).await;
            return;
        }
        gm().gold += 100;
        g::add_xp(40);
        let again = screens::result(false, id, &[], &[], &[], 0, 0, false).await;
        spend().await;
        save_soft();
        if !again {
            back(&id);
            return;
        }
    }
}
/// Хто полетів, а хто лишився: повертає нове військо та втрати.
fn count(left: &[(i32, i32)]) -> (Squads, Squads) {
    let (mut army, mut lost) = (vec![], vec![]);
    for (i, Squad(id, n, x)) in g().army.iter().enumerate() {
        let k = left.iter().find(|q| q.0 == i as i32).map_or(0, |q| q.1);
        if k < *n {
            lost.push(Squad(*id, n - k, *x));
        }
        if k > 0 {
            army.push(Squad(*id, k, *x));
        }
    }
    (army, lost)
}
/// Штурм замку: три бої поспіль, втрати й мана переходять далі.
async fn assault() {
    let was = g().army.clone();
    let mut fell: Map<i32> = Map::new();
    p().store();
    SIEGE.set(None);
    let list: [Id; 3] = ["s_wall".into(), "s_yard".into(), "s_throne".into()];
    let mut r = Outcome::default();
    for (i, id) in list.iter().enumerate() {
        let go = compare(*id).await;
        if go {
            r = fight(*id).await;
        }
        if !go || !r.win {
            SIEGE.set(None);
            gm().army = was;
            if go {
                gm().gold += 100;
                g::add_xp(40);
                screens::result(false, *id, &[], &[], &[], 0, 0, false).await;
                spend().await;
                save_soft();
            } else if i > 0 {
                toast("Штурм перервано. Замок знову замкнувся");
            }
            changed();
            back("s_wall");
            return;
        }
        SIEGE.set(Some(r.mana));
        if i < 2 {
            let (army, lost) = count(&r.left);
            for Squad(q, n, _) in lost {
                *fell.entry(q).or_insert(0) += n;
            }
            gm().army = army;
            changed();
            talk(&g::hero_name(), ["Брама наша! Не спинятися, у дворі нас уже чекають.", "Двір узято. Лишилася тераса. Він там сам обрав, де стояти."][i], &["Уперед!"]).await;
        }
    }
    SIEGE.set(None);
    for id in &list[..2] {
        gm().won.push(*id);
        wm().clear_site(*id);
        let b = db::battle(id);
        gm().gold += b.gold;
        g::add_xp(b.xp);
    }
    reward(list[2], &r).await;
    for (id, n) in fell {
        *gm().fallen.entry(id).or_insert(0) += n;
    }
    wm().gate_state();
    save_soft();
}
/// Нагорода за перемогу й рух завдань.
async fn reward(id: Id, r: &Outcome) {
    let b = db::battle(&id);
    let (army, lost) = count(&r.left);
    // хто повернувся, той несе вже менше
    let first = !won(&id);
    let gold = (b.gold as f32 * if first { 1.0 } else { 0.6 } * (1.0 + g::stat("spoils") as f32 / 100.0)) as i32;
    let xp = (b.xp as f32 * if first { 1.0 } else { 0.6 } * (1.0 + g::skp("d_learn"))) as i32;
    // «Перша допомога» ставить частину полеглих на ноги одразу
    let aid = g::skp("d_aid");
    let saved: Vec<(Id, i32, i32)> = lost.iter().map(|q| (q.0, (q.1 as f32 * aid).round() as i32, q.2)).filter(|q| q.1 > 0).collect();
    let more = if g::rank_of("d_fame") > 0 { 2 } else { 1 };
    {
        let mut s = gm();
        s.army = army;
        s.fallen.clear();
        for Squad(q, n, _) in &lost {
            *s.fallen.entry(*q).or_insert(0) += n;
        }
        s.gold += gold;
        if !b.night && !s.won.contains(&id) {
            s.won.push(id);
        }
        // у вербувальників з'являються нові люди
        for (k, n) in s.stock.iter_mut() {
            *n += more * match db::unit(k).lead {
                ..=12 => 6,
                13..=20 => 5,
                21..=30 => 4,
                31..=40 => 3,
                41..=60 => 2,
                _ => 1,
            };
        }
    }
    wm().clear_site(id);
    snd::play("ok", 1.0);
    if let Some(l) = b.loot.filter(|_| first) {
        g::gain(l);
    }
    for q in &saved {
        g::join(q.0, q.1, q.2);
        if let Some(n) = gm().fallen.get_mut(&q.0) {
            *n -= q.1;
        }
    }
    gm().fallen.retain(|_, n| *n > 0);
    let up = g::drill_army(xp);
    let back: Vec<(Id, i32)> = saved.iter().map(|q| (q.0, q.1)).collect();
    screens::result(true, id, &lost, &back, &up, gold, xp, first).await;
    g::add_xp(xp);
    spend().await;
    let st = g().clone();
    match id.s() {
        "b_heart" => {
            gm().bog = 5;
            toast("Дід Мочар заснув. Повернися до Одарки");
        }
        x if x.starts_with("b_") => {
            if st.bog == 2 && won("b_dam") && won("b_nest") {
                let done = found("bells");
                gm().bog = if done { 4 } else { 3 };
                toast(if done { "Дзвони вже озвалися. Шлях до Серця відкрито" } else { "Стежка до дзвонів вільна. Вони на сході" });
            }
        }
        x if x.starts_with("q_") => {
            if let Some(d) = db().side.iter().find(|d| d.battle == Some(id)) {
                toast(format!("{}: повернися до того, хто просив ({})", d.name, d.who));
            }
        }
        _ if b.again => toast("Тут порожньо. Але за день-другий прийдуть інші"),
        x if x.starts_with("n_") => toast("До наступної ночі тут спокійно"),
        "s_throne" => {
            gm().snow = 5;
            toast("Морозяра здолано. Повернися до Горицвіти");
        }
        x if x.starts_with("s_") => {
            if st.snow == 2 && won("s_pass") && won("s_lake") {
                let lens = found("lens");
                gm().snow = if lens { 4 } else { 3 };
                toast(if lens { "Брама замку вже відтала. Час для штурму" } else { "Шлях до обсерваторії вільний" });
            }
        }
        "c_lady" => {
            gm().city = 5;
            toast("Туман розходиться. Повернися до Пилипа");
        }
        x if x.starts_with("c_") => {
            if st.city == 2 && won("c_gate") && won("c_stairs") {
                gm().city = 3;
                toast("Туман відступив від каплиці. Спустися в підземелля");
            } else if id == "c_crypt" && st.city < 4 {
                gm().city = 4;
                toast("Ліхтар сходу твій. Пані Сутінь чекає на верхній площі");
            }
        }
        _ if ["farm", "bridge", "fort"].iter().all(|w| won(w)) && (st.stage == 1 || st.stage == 2) => {
            gm().stage = 3;
            toast("Попільників розбито. Повернися до старости Маркіяна");
        }
        _ if st.stage == 2 => toast(format!("Місце вільне: {} із 3", ["farm", "bridge", "fort"].iter().filter(|w| won(w)).count())),
        _ => {}
    }
    changed();
    save_soft();
}
