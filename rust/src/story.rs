//! Сюжет: розмови, завдання, вибори, нагороди за бої.
use crate::battle::{self, Outcome};
use crate::db::{self, Id, Map, db, item};
use crate::g::{self, Squad, Squads, changed, found, g, gm, toast, won};
use crate::game::{SIEGE, fight, go_land, spend};
use crate::player::{p, pm, save_soft};
use crate::screens::{self, compare, recruit, say, shop, talk};
use crate::terrain::Land;
use crate::world::{Act, Use, w, wm};
use crate::{bog, far, keep, rt, sand, snd};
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
    if let Some(k) = crate::tale::stand_in(&u.act) {
        crate::tale::meet(k).await;
        return;
    }
    match u.act {
        Act::Elder => elder().await,
        Act::Recruiter => {
            if g().stage == 0 {
                say("Богдан Кремінь", "Капітанко! Живі... Люди готові стати під твій стяг. Лідерство одне на всіх: можеш вести багато простих людей, а можеш жменю добірних.").await;
            }
            recruit("Вербувальник Богдан Кремінь", &db().u.recruits).await;
            save_soft();
        }
        Act::Seller => {
            let t = if g().chest { "Знайшла скриню? То ж казали правду! Ось крам, вибирай." } else { "Кажуть, під червоним деревом на заході заставники ховали скриню. А доки шукаєш, глянь, що є в мене." };
            talk("Оляна", t, &["Показуй"]).await;
            shop("Оляна", "olana").await;
            save_soft();
        }
        Act::Pylyp => pylyp().await,
        Act::Horytsvita => horytsvita().await,
        Act::Odarka => odarka().await,
        Act::Solomia => solomia().await,
        Act::Keeper => keeper().await,
        Act::Hearth => hearth().await,
        Act::Bowl(i) => {
            sand::touch(i);
            save_soft();
        }
        Act::Hamlet(i) => hamlet(i).await,
        Act::School(i) => {
            let p = &w().def.pois[i];
            let (who, line) = p.text.split_once('|').unwrap();
            crate::teach::first("school").await;
            talk(who, line, &["До навчання"]).await;
            screens::school(who).await;
            save_soft();
        }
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
        Act::Board => board().await,
        Act::Trial => try_all().await,
        Act::Tailor => olenka().await,
        Act::Dice => {
            // світ не можна тримати зайнятим, поки відкрите вікно
            let id = w().land.id();
            crate::dice::sit(id).await
        }
        Act::Nest => nest().await,
        Act::Altar(i) => altar(i).await,
        Act::Side(i) => side(i).await,
        Act::Spot(i, k) => spot(i, k).await,
        Act::Camp => camp().await,
        Act::Drill => drill().await,
        Act::Lens(k) => {
            wm().turn_lens(k);
            save_soft();
        }
        Act::Gate(to) => {
            if to == "crypt" && g().city < 3 && g().dawn == 0 {
                say(&g::hero_name(), "Двері під каплицею тримає туман. Спершу треба звільнити браму й сходи.").await;
            } else {
                go_land(to).await;
            }
        }
        Act::Sign(t, x) => {
            snd::play("page", 1.0);
            say(t, x).await;
        }
        Act::Box { key, gold, items, node, gems, .. } => {
            snd::play("chest", 0.9);
            wm().open_chest(&node, false);
            wm().drop_glow(key);
            gm().found.push(key);
            crate::deeds::add("chests", 1);
            rt::sleep(0.9).await;
            snd::play("coins", 1.0);
            let gold = lucky(gold);
            gm().gold += gold;
            let mut names = vec![];
            if gems > 0 {
                gm().gems += gems;
                names.push(format!("рунні кристали: {gems}"));
            }
            for i in items {
                // «#» — сувій із закляттям
                if let Some(s) = i.strip_prefix('#') {
                    let lv = g::teach(s.into());
                    if lv == 0 {
                        gm().gold += 80;
                    }
                    names.push(if lv == 0 { "сувій, який ти вже знаєш (80 золота)".into() } else { format!("сувій «{}», рівень {}", db::spell(s).name, "I".repeat(lv as usize)) });
                    continue;
                }
                // повтору не буде: замість нього річ, якої ще немає
                let i = if g().items.contains(&i) { g::other_item(&i).unwrap_or(i) } else { i };
                g::gain(i);
                let it = item(&i);
                names.push(format!("{} ({}, {})", it.name, db().i.slots[&it.slot].to_lowercase(), db::item_text(&i)));
            }
            say("Скриня", &format!("{gold} золота{}.", names.iter().map(|n| format!(", {n}")).collect::<String>())).await;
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
        Act::Tale(k) => crate::tale::meet(k).await,
        Act::Pick(k) => crate::tale::pick(k).await,
        Act::Find(k, kind) => find(k, kind).await,
        Act::Stone(k) => {
            let n = k as i32 + w().def.stone_base;
            if g().stones.contains(&n) {
                let stone = w().def.stones[k].name.clone();
                if talk(&stone, "Камінь теплий. Він пам'ятає всі дороги, якими ти {ходила~ходив}.", &["Карта цієї землі", "Інша земля", "Відійти"]).await == 1 {
                    crate::tale::roads("Куди?").await;
                } else {
                    screens::map().await;
                }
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
/// Наскільки щедра земля: далі небезпечніше, але й знахідки більші.
fn bounty() -> (f32, i32) {
    use crate::terrain::Land;
    match w().land {
        l @ Land::Wild(_) => crate::wild::bounty(l),
        Land::Home => (0.7, 1),
        Land::City => (1.2, 1),
        Land::Snow => (1.8, 1),
        Land::Crypt => (1.8, 1),
        Land::Bog => (2.5, 2),
        _ => (3.2, 2),
    }
}
/// Підбирає торбу або прапорець. `by` — ім'я помічника, якщо підняв він.
pub fn grab(k: usize, by: Option<&str>) {
    let def = w().def;
    let Some(kind) = def.finds.get(k).map(|f| f.kind) else { return };
    wm().take_find(k);
    let (gold, lead) = bounty();
    // торба повертається за три доби, а прапорець один на гру
    let back = g::now() + if kind == "sack" { 3.0 } else { 1e6 };
    gm().regrow.insert(Id::new(&format!("{}{k}", def.pref)), back);
    let who = by.map_or("Знайдено".to_string(), |n| format!("{n} приносить"));
    if kind == "sack" {
        let n = lucky(((22 + (k as i32 * 7) % 9) as f32 * gold) as i32);
        gm().gold += n;
        snd::play("coins", 0.8);
        toast(format!("{who}: {n} золота"));
    } else {
        gm().lead += lead;
        g::sync();
        snd::play("cloth", 0.8);
        let all = g::stat("lead");
        toast(format!("{who}: прапорець, лідерство +{} (тепер {all})", lead * 5));
    }
    changed();
}
async fn find(k: usize, kind: Id) {
    if crate::world::loot(&kind) {
        grab(k, None);
        save_soft();
        return;
    }
    wm().take_find(k);
    let key = format!("{}{k}", w().def.pref);
    gm().found.push(Id::new(&key));
    match kind.s() {
        "note" => {
            snd::play("page", 1.0);
            // у нових земель свої записки, у решти спільні
            let l = db().tale.notes.get(&g().land).filter(|l| !l.is_empty()).unwrap_or(&db().notes);
            let have = l.iter().filter(|q| g().notes.contains(&q.0)).count();
            let t = &l[have % l.len()];
            gm().notes.push(t.0.clone());
            say(&t.0, &t.1).await;
            toast("Досвід +10");
            g::add_xp(10);
            spend().await;
        }
        _ => {
            snd::play("page", 1.0);
            gm().gems += 1;
            toast(format!("Рунний кристал. Тепер їх {}: Школа чарів чекає", g().gems));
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
        say(who, "{Жива~Живий}? Дай руку... тепла. Вибач, капітанко, тут треба перевіряти.").await;
        say(who, "Коли вогонь ішов на місто, Пані Сутінь зіткала туман, щоб нас сховати. Дев'ять років тому. Вогонь минув, а туман лишився, і люди в ньому розтанули. Я запалюю ліхтарі, вона гасить.").await;
        say(&g::hero_name(), "Дев'ять років? Сьома застава впала три ночі тому. Той самий вогонь.").await;
        say(who, "Три ночі?.. Туман плутає лічбу. Не слухай старого. Звільни Південну браму та Сходи ткачів. Ткалі стріляють згори, тож шукай другі сходи збоку. Я маю людей і крам.").await;
        gm().city = 2;
        toast("Нове завдання: Ліхтар Сутіні");
        snd::play("page", 1.0);
        changed();
    } else if st == 5 {
        say(who, "Світає. Я вже й забув, якого воно кольору.").await;
        say(who, "Її веретено ще тепле. Вона ткала ним не кайдани, а ковдру. Просто не вміла вчасно зупинитися.").await;
        say(&g::hero_name(), "Вона сказала: дякую, тепер тримай ти. Що тримати, Пилипе?").await;
        say(who, "Не знаю. Але рука в тебе тепла, то вдержиш. Візьми веретено. Магія +2, мана +4.").await;
        gm().magic += 2;
        gm().mana_max += 4;
        gm().city = 6;
        snd::play("ok", 1.0);
        open_portals();
        changed();
        save_soft();
        say("Туман розійшовся", "Сутінь бачить небо. Щоранку о шостій її мертві йдуть на роботу, а біля брами тебе чекає ткаля, яка щось знає про кульгавого сотника.").await;
    }
    let line = if g().city < 6 { "Чим допомогти?" } else { "Гарного ранку, капітанко." };
    trade(who, line, "Військо Пилипа-ліхтарника", &db().u.recruits_city, "pylyp").await;
}

// ---------- побічні завдання ----------
pub async fn side(i: usize) {
    let d = &db().side[i];
    if d.id.starts_with("reg_") {
        crate::teach::first("regalia").await;
    }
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
    if let Some(m) = d.mate {
        wm().leave(i);
        keep::welcome(m);
    }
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
        got.push(format!("{} ({})", item(&i).name, db::item_text(&i)));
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
        g::join(u, n, db::RANKS[1].1, 0);
        got.push(format!("загін: {}, {n}", db::unit(&u).name.to_lowercase()));
    }
    g::sync();
    snd::play("ok", 1.0);
    changed();
    say(&d.who, &c.text).await;
    say("Завдання виконано", &format!("«{}». Нагорода: {}. Досвід +{}.", d.name, if got.is_empty() { "добра пам'ять".into() } else { got.join("; ") }, c.xp)).await;
    if let Some(m) = d.mate {
        let q = &db().c.mates[&m];
        say("Новий супутник", &format!("{}, {}. Допомагає в бою дією «{}». Обрати, хто йде поруч, можна в меню паузи, у таборах і на заставі.", q.name, q.title.to_lowercase(), db().m.acts[&q.act].name)).await;
    }
    if let Some(m) = d.by {
        say("Повна сила", &format!("{}: дія в бою стала сильнішою, а прибавка вдвічі більша.", db().c.mates[&m].name)).await;
    }
    g::add_xp(c.xp);
    spend().await;
    save_soft();
}
/// Дошка полювань: узяти замовлення або забрати винагороду.
async fn board() {
    crate::teach::first("hunts").await;
    let land = Id::new(w().land.id());
    loop {
        let l: Vec<&'static db::Side> = db().side.iter().filter(|d| d.hunt.is_some() && d.land == land).collect();
        let mut names: Vec<String> = l.iter().map(|d| format!("{}: {}", d.name, match g::side_state(&d.id) {
            0 => "нове замовлення",
            2 => "виконано",
            _ if g::side_ready(d) => "забрати винагороду",
            _ => "у роботі",
        })).collect();
        names.push("Відійти".into());
        let o: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let k = talk("Дошка полювань", "Папірці прибито різними цвяхами. На одному хтось домалював звірові корону.", &o).await;
        let Some(d) = l.get(k) else { return };
        let h = d.hunt.as_ref().unwrap();
        match g::side_state(&d.id) {
            0 => {
                if talk(&d.name, &d.ask, &["Беру замовлення", "Не зараз"]).await == 0 {
                    gm().side.insert(d.id, 1);
                    wm().side_state();
                    snd::play("page", 1.0);
                    say(&d.name, "Іди за позначкою на компасі. Слідів три, і кожен щось розповідає про звіра. Біля лігва доведеться обрати, як готуватися: вгадаєш слабкість, і бій буде легшим.").await;
                    changed();
                    save_soft();
                }
            }
            1 if g::side_ready(d) => {
                gm().side.insert(d.id, 2);
                gm().gold += h.gold;
                for (k, v) in &h.stat {
                    *gm().extra.entry(*k).or_insert(0) += v;
                }
                crate::deeds::add("hunts", 1);
                g::sync();
                snd::play("coins", 1.0);
                changed();
                say(&d.name, &format!("{} Нагорода: {} золота, {} назавжди, досвід +{}.", d.done, h.gold, db::stat_text(&h.stat), h.xp)).await;
                g::add_xp(h.xp);
                spend().await;
                save_soft();
            }
            1 => say(&d.name, if g::trail_done(d) { "Лігво знайдено. Звір чекає там, де позначка." } else { "Слід іще теплий. Іди за позначкою на компасі." }).await,
            _ => say(&d.name, &d.done).await,
        }
    }
}
/// Вибір помічника. Решта малят теж лишається при заставі: змінити можна будь-коли.
async fn nest() {
    snd::play("cloth", 0.8);
    say("Гніздо край дороги", "У перекинутому кошику з сіном четверо малят. Поруч слід від воза, який дуже поспішав. Усі четверо дивляться на тебе так, ніби ти {запізнилася~запізнився}.").await;
    let l: Vec<(&Id, &db::PetDef)> = db().c.pets.iter().collect();
    let mut o: Vec<String> = l.iter().map(|(_, d)| format!("{}, {}", d.name, d.kind.to_lowercase())).collect();
    o.push("Подумаю ще".into());
    let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    loop {
        let k = talk("Хто піде з тобою?", "Помічник росте разом із тобою: чує скарби, щось знаходить і допомагає в бою. Інших заберуть на заставу, і ти зможеш поміняти їх у вікні помічника.", &o).await;
        let Some((id, d)) = l.get(k) else { return };
        let a: Vec<String> = d.acts.iter().zip(crate::pet::OPEN).map(|(a, n)| format!("{} ({n} рівень)", db().m.acts[a].name)).collect();
        if talk(&format!("{}, {}", d.name, d.kind.to_lowercase()), &format!("{} Умітиме: {}. Додає: {}.", d.bio, a.join(", "), db::stat_text(&d.stats)), &["Ходімо зі мною", "Глянути інших"]).await != 0 {
            continue;
        }
        crate::pet::take(**id);
        for (q, _) in &l {
            gm().pets.entry(**q).or_insert(0);
        }
        wm().drop_nest();
        snd::play("ok", 1.0);
        toast(format!("{} тепер із тобою. Меню паузи, «Помічник»", d.name));
        crate::teach::first("pet").await;
        save_soft();
        return;
    }
}
/// На п'ятому рівні помічник обирає вдачу.
pub async fn pet_way() {
    let Some(id) = g().pet else { return };
    if crate::pet::level(&id) < crate::pet::WAY || g().petways.contains_key(&id) {
        return;
    }
    let d = crate::pet::def(&id);
    let w: Vec<(&Id, &db::PetWay)> = db().c.pet_ways.iter().collect();
    let o: Vec<String> = w.iter().map(|(_, q)| format!("{}: {}", q.name, q.text)).collect();
    let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    let k = talk(&format!("{} підростає", d.name), "Видно вже й характер. Яким він буде? Вдачу обирають один раз.", &o).await;
    if let Some((w, q)) = w.get(k) {
        gm().petways.insert(id, **w);
        g::sync();
        changed();
        snd::play("magic", 0.9);
        toast(format!("{}: {}", d.name, q.name.to_lowercase()));
        save_soft();
    }
}
/// На п'ятнадцятому рівні помічник виростає в когось: один вибір назавжди.
pub async fn pet_path() {
    use crate::pet;
    let Some(id) = g().pet else { return };
    if pet::level(&id) < pet::PATH || g().petpath.contains_key(&id) {
        return;
    }
    let d = pet::def(&id);
    let l = pet::paths(&id);
    let o: Vec<String> = l.iter().map(|q| format!("{}: {}", q.1, q.2)).collect();
    let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    let k = talk(&format!("{} уже не малюк", d.name), "П'ятнадцятий рівень. Пора вирішити, ким він виросте. Вибір один і назавжди.", &o).await;
    if let Some(q) = l.get(k) {
        gm().petpath.insert(id, q.0.into());
        g::sync();
        changed();
        snd::play("magic", 0.9);
        toast(format!("{} тепер {}", d.name, q.1));
        save_soft();
    }
}
/// Тестова скриня: усе вбрання й усі коні одразу. Прибрати, коли речі розійдуться по завданнях.
async fn try_all() {
    use crate::{kit, pet};
    snd::play("chest", 0.9);
    let n = kit::PIECES.iter().filter(|p| kit::give(p.0)).count();
    if n > 0 {
        toast(format!("Відкрито все вбрання й усіх коней: {n}"));
    }
    if g().pet.is_none() {
        pet::take("cat".into());
        for k in db().c.pets.keys() {
            gm().pets.entry(*k).or_insert(0);
        }
    }
    loop {
        let id = g().pet.unwrap();
        let (d, l) = (pet::def(&id), pet::level(&id));
        let up = format!("{}: +5 рівнів (зараз {l})", d.name);
        match talk("Тестова скриня", "Тут усе для проби: вбрання для звірів, вигляди коня і рівні помічника. Потім скриню буде прибрано.", &["Гардероб", &up, "Обрати іншого помічника", "Повернути перший рівень", "Закрити"]).await {
            0 => screens::wardrobe().await,
            1 => {
                let to = (l + 5).min(pet::TOP);
                gm().pets.insert(id, (1..to).map(pet::need).sum());
                g::sync();
                changed();
                snd::play("magic", 0.7);
                pet_way().await;
                pet_path().await;
            }
            2 => {
                let l: Vec<Id> = db().c.pets.keys().copied().collect();
                let o: Vec<&str> = l.iter().map(|k| pet::def(k).name.as_str()).collect();
                if let Some(k) = l.get(talk("Тестова скриня", "Хто піде з тобою?", &o).await) {
                    pet::take(*k);
                }
            }
            3 => {
                gm().pets.insert(id, 0);
                g::sync();
                changed();
            }
            _ => break,
        }
    }
    save_soft();
}
/// Мандрівна кравчиня, що шиє для звірів. Її завдання з'являться, коли вбрання роздадуть по світу.
async fn olenka() {
    let hello = match g().pet.as_ref().map(|p| p.s()) {
        Some("cat") => "О, котик! Мірку зніму сама, тільки тримай його за всі чотири лапи. І за хвіст. І молися.",
        Some("jay") => "Жар-сойка! Шовк чи вовна? Вовна горить повільніше, я перевіряла. Двічі.",
        Some("pup") => "Яке вовченятко! Чотири лапи, один ніс, нуль терпіння. Знаю таких, шию на виріст.",
        Some("chick") => "Кам'яний... Голки об нього ламаються. Та я Оленка, я й дзвін підрублю, якщо треба.",
        _ => "Я Оленка. Шию для тих, хто не вміє скаржитися: котів, вовків, коней, одного індика. Приходь зі звіром.",
    };
    loop {
        match talk("Кравчиня Оленка", hello, &["Покажи вбрання", "Чому саме звірам?", "Бувай"]).await {
            0 => screens::wardrobe().await,
            1 => say("Кравчиня Оленка", "Людям я шила сім років. То тисне, то повнить, то сусідка має таке саме. А пес одягнув жилетку й дивиться на тебе, наче ти йому подарувала небо. Відтоді вожу голки возом і шукаю, кому ще холодно.").await,
            _ => return,
        }
    }
}
/// Вівтар: одні стережуть, другі питають. Дар обирають один раз, і він лишається назавжди.
async fn altar(i: usize) {
    let land = w().land;
    let def = w().def;
    let p = &def.pois[i];
    let key = far::poi_key(land, i);
    if found(&key) {
        toast("Вівтар уже дав тобі свій дар");
        return;
    }
    crate::teach::first("altar").await;
    let mut gifts = p.key.split('|');
    let guard = gifts.next().unwrap();
    let mut text = p.text.split('|');
    let intro = text.next().unwrap();
    if guard == "?" {
        if g().nights.get(&key).copied().unwrap_or(0) == g().day {
            toast("Камінь мовчить. Спитає знову завтра");
            return;
        }
        let q: Vec<&str> = text.collect();
        let k = talk(&p.name, &format!("{intro}\n\n«{}»", q[0]), &[q[1], q[2], q[3], "Відійти й подумати"]).await;
        if k == 3 {
            return;
        }
        if k.to_string() != q[4] {
            let day = g().day;
            gm().nights.insert(key, day);
            snd::play("error", 0.6);
            say(&p.name, "Світло в чаші гасне. Не сердито, радше розчаровано. Камінь спитає знову завтра.").await;
            save_soft();
            return;
        }
        snd::play("ok", 0.9);
    } else {
        if !won(guard) {
            toast(format!("Вівтар стережуть: {}", db::battle(guard).name));
            return;
        }
        say(&p.name, intro).await;
    }
    let l: Vec<(Id, i32)> = gifts.map(|q| q.split_once(':').unwrap()).map(|(k, v)| (k.into(), v.parse().unwrap())).collect();
    let mut o: Vec<String> = l.iter().map(|(k, v)| format!("{} +{v}", db().i.stat_names[k])).collect();
    o.push("Повернуся пізніше".into());
    let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    let k = talk(&p.name, "Вівтар готовий віддати дар. Він один, і він назавжди. Що візьмеш?", &o).await;
    let Some((s, v)) = l.get(k).copied() else { return };
    {
        let mut st = gm();
        *st.extra.entry(s).or_insert(0) += v;
        st.found.push(key);
    }
    g::sync();
    wm().drop_glow(key);
    snd::play("magic", 1.0);
    changed();
    toast(format!("Дар вівтаря: {} +{v}", db().i.stat_names[&s]));
    g::add_xp(100);
    spend().await;
    save_soft();
}
/// Перед лігвом: який спосіб підказали сліди.
async fn prepare(id: Id) {
    battle::PREP.set(false);
    let Some(h) = db().side.iter().find(|d| d.battle == Some(id)).and_then(|d| d.hunt.as_ref()) else { return };
    let o: Vec<&str> = h.ways.iter().map(|s| s.as_str()).collect();
    let k = talk("Біля лігва", "Пригадай сліди. Як готуватимешся?", &o).await;
    battle::PREP.set(k == h.right);
    say("Біля лігва", if k == h.right { "Звір заревів і позадкував. Ти {знала~знав}, чого він боїться. Він ослаблений: чверть здоров'я й п'ята частина сили зникли." } else { "Звір навіть не озирнувся. Доведеться битися чесно." }).await;
}
async fn spot(i: usize, k: usize) {
    let d = &db().side[i];
    snd::play("cloth", 0.8);
    wm().take_spot(i, k);
    gm().found.push(Id::new(&format!("{}_{k}", d.id)));
    say(&d.name, &d.spots[k].text).await;
    if d.trail {
        let done = g::trail_done(d);
        wm().side_state();
        toast(if done { format!("{}: слід привів до сховку. Він на компасі", d.name) } else { format!("{}: слід {} із {}", d.name, g::trail(d), d.spots.len()) });
        changed();
        save_soft();
        return;
    }
    let (a, b) = g::side_count(d);
    toast(if a >= b { format!("{}: усе зібрано. Повернися: {}", d.name, d.who) } else { format!("{}: {a} із {b}", d.name) });
    changed();
    save_soft();
}

/// Далека оселя: найм і крам, якого більше ніде немає.
async fn hamlet(i: usize) {
    let def = w().def;
    let p = &def.pois[i];
    let (who, line) = p.text.split_once('|').unwrap();
    let mut k = p.key.split('|');
    let (key, rec) = (k.next().unwrap(), k.next().unwrap());
    if !g().shops.contains_key(key) {
        gm().shops.insert(key.into(), vec![]);
    }
    trade(who, line, &p.name, far::recruits(rec), key).await;
}

async fn odarka() {
    let who = "Одарка-перевізниця";
    let st = g().bog;
    if st < 2 {
        say(who, "Сухі чоботи. Отже, порталом. Вітаю на Гаті. Говори тихіше, вода чує.").await;
        say(who, "Дід Мочар стеріг цю драговину ще до князів. Щовечора йому дзвонили, щоб знав: люди вдома, усе гаразд. Дев'ять років тому дзвони замовкли. Він вирішив, що всі потонули, і пішов шукати.").await;
        say(&g::hero_name(), "І кого знаходить, того забирає?").await;
        say(who, "До себе. На дно. Він думає, що рятує. Звільни Стару гать і Павучий ліс, тоді стежка до дзвонів буде чиста. І не йди за вогниками. Вони показують те, від чого ти {втекла~втік}.").await;
        gm().bog = 2;
        toast("Нове завдання: Дзвони Драговини");
        snd::play("page", 1.0);
        changed();
    } else if st == 5 {
        say(who, "Вода сьогодні пішла вниз. На палець. Дід так зітхає.").await;
        say(who, "Серце Драговини лиши собі. Дід не образиться. Він тепер спить і вперше не ворушиться уві сні. Атака +3, здоров'я +40.").await;
        {
            let mut s = gm();
            *s.extra.entry("atk".into()).or_insert(0) += 3;
            *s.extra.entry("hp".into()).or_insert(0) += 40;
        }
        g::sync();
        say(&g::hero_name(), "Він казав про джерело. Казав, вода не вміє жаліти.").await;
        say(who, "Є таке. За трьома вогниками. Я туди пасажирів не вожу. Назад вони йдуть пішки й мовчать.").await;
        gm().bog = 6;
        snd::play("ok", 1.0);
        changed();
        save_soft();
        open_portals();
        say("Дзвони над водою", "Драговина знову чує дзвони. Лишилося джерело, що показує минуле. Знахарка Квітка знає дорогу.").await;
    }
    let line = if g().bog < 6 { "Чим допомогти?" } else { "Слухай. Дзвонять." };
    trade(who, line, "Військо Драговини", &db().u.recruits_bog, "bog").await;
}

// ---------- Вигорілі Піски ----------
async fn solomia() {
    let who = "Караванниця Соломія";
    let st = g().sand;
    if st < 2 {
        say(who, "Стій у затінку й говори повільно. Тут і слова висихають. Ти з тих, що з півночі? Із застави?").await;
        say(who, "Перша застава стоїть за пісками. Капітанка Жарина присягнула, що вогонь на ній не згасне ніколи. Дев'ять років тому він пішов звідти й спалив усе, до чого дійшов.").await;
        say(&g::hero_name(), "Він ходив від застави до застави. Моя була сьома.").await;
        say(who, "Кажуть, вона досі там. Сидить у самому полум'ї й нікого не підпускає. Володарка попелу. У брамі стоїть вогняна завіса, її тримають п'ять чаш на сході. Але спершу звільни Соляний шлях і Скляне поле, бо не дійдеш. Люди й крам у мене є.").await;
        gm().sand = 2;
        toast("Нове завдання: Присяга вогню");
        snd::play("page", 1.0);
        changed();
    } else if st == 5 {
        say(who, "Дим став рівний. Уперше на моїй пам'яті. Іди до вогнища, капітанко. Спитай її. Хтось мусив спитати її ще тоді.").await;
    }
    let line = match g().sand {
        6.. => "Попіл сиплеться гущі. Я тримаю караван запряженим.",
        _ => "Вода, тінь, військо. Чого бракує?",
    };
    trade(who, line, "Військо Семи Криниць", &db().u.recruits_sand, "sand").await;
}
/// Останнє рішення й кінець історії.
async fn hearth() {
    let who = "Жарина, Перша капітанка";
    say(who, "Дев'ять років я не сідала біля вогню. Лише в ньому. Дивно. Коліна пам'ятають, як це робиться.").await;
    say(&g::hero_name(), "Ти спалила сім застав. Скажи навіщо.").await;
    say(who, "Ти {присягала~присягав}. Я чую це по тому, як ти стоїш. Скажи: коли присяга важча за тих, кого вона боронить, що тоді?").await;
    say(&g::hero_name(), "Я {прийшла~прийшов} питати, а не відповідати.").await;
    let pal = g().mate;
    if let Some(m) = pal {
        let (n, t) = match m.s() {
            "taras" => ("Тарас Жук", "Я тої ночі пішов по вугілля. Для твого вогню, виходить."),
            "mriana" => ("Мряна", "Я знала одну таку. Вона теж хотіла тільки захистити."),
            "hnat" => ("Гнат Турник", "Громко каже, що їй не жарко. Каже, їй важко. Він рідко помиляється."),
            "kvitka" => ("Квітка", "У вас опіки. На долонях. Наче ви щось притискали. Дуже довго. Можна я..."),
            _ => ("Іскра", "Капітанко Жарино. Я прочитала їхні імена вголос. Усі до одного."),
        };
        say(n, t).await;
    }
    say(who, "Ти дужа. Дужча за мене. То, може, й удержиш. Відсунься, {дівчинко~хлопче}. Я втомилася. Я на хвилинку заплющу очі. Лише на хвилинку.").await;
    say(&g::hero_name(), "Стривай. Що вдержу? Жарино!").await;
    snd::play("fall", 0.8);
    say(who, "Не дай йому встати...").await;
    snd::pitched("horn", 1.0, 0.5);
    say(&g::hero_name(), "Вона розсипалася. Не як вороги. Як та, хто нарешті ліг. Вугілля під нею ще зберігає форму її рук.").await;
    {
        let mut s = gm();
        *s.extra.entry("atk".into()).or_insert(0) += 5;
        *s.extra.entry("magic".into()).or_insert(0) += 3;
        *s.extra.entry("lead".into()).or_insert(0) += 100;
        s.sand = 6;
    }
    wm().fire_gate();
    g::sync();
    snd::play("ok", 1.0);
    changed();
    save_soft();
    toast("Атака +5, магія +3, лідерство +100");
    say("Перша застава мовчить", "Попіл мав спинитися. Він не спинився. Поговори з колишньою жрицею Іскрою в таборі Семи Криниць.").await;
}

// ---------- застава ----------
async fn keeper() {
    let who = "Писар Овсій";
    if !g().keep.contains_key("met") {
        gm().keep.insert("met".into(), 1);
        say(who, "Капітанко. Я був писарем на Сьомій. Пишу швидко, бігаю погано, тому того вечора поїхав по папір.").await;
        say(who, "Мури тримаються. Люди приходять самі. Скажи, що будувати, і дай золота. Кожну будівлю можна поліпшити двічі, і кожна щось дає тобі назавжди.").await;
    }
    loop {
        match screens::outpost().await {
            1 => recruit("Застава: військо", Vec::leak(g::keep_hire())).await,
            2 => shop("Застава", "keep").await,
            3 => mates().await,
            _ => break,
        }
    }
    save_soft();
}
/// Вікно супутників і їхні розмови.
pub async fn mates() {
    while let Some(m) = screens::mates().await {
        let d = &db().c.mates[&m];
        let i = db().side.iter().position(|q| q.id == d.quests[1]).unwrap();
        let q = &db().side[i];
        match g::side_state(&q.id) {
            2 => {
                let k = (g().won.len() + g().found.len()) % d.talks.len();
                say(&d.name, &d.talks[k]).await;
            }
            0 if !keep::open(&q.land) => {
                let k = (g().won.len() + g().day as usize) % d.talks.len();
                say(&d.name, &d.talks[k]).await;
                say(&d.name, &format!("Є одна справа. Але спершу треба дістатися далі: {}.", db().lands[&q.land].title)).await;
            }
            _ => side(i).await,
        }
    }
    save_soft();
}

/// Маркітант у польовому таборі.
async fn camp() {
    loop {
        let c = g::heal_cost();
        let n: i32 = g().fallen.values().sum();
        let sick = g::hurt_count();
        let night = g::night();
        let t = if sick > 0 { format!("Сідай до вогню, капітанко. Поранених: {sick}. Переночуйте в мене, і вони самі стануть на ноги, без грошей.{}", if n > 0 { format!(" А полеглих {n}, і це {c} золота.") } else { String::new() }) } else if n > 0 { format!("Сідай до вогню, капітанко. Полеглих з останнього бою: {n}. За {c} золота поставлю їх на ноги.") } else { "Сідай до вогню, капітанко. Усі твої цілі, то й мені легше.".into() };
        let heal = if n > 0 { format!("Повернути полеглих ({c} зол.)") } else { "Лікувати нікого".into() };
        match talk("Маркітант", &t, &["Найняти військо", "Подивитися крам", &heal, if night { "Відпочити до ранку" } else { "Відпочити до ночі" }, "Супутники", "Бувай"]).await {
            0 => {
                let land = w().land;
                let l = match land {
                    Land::Wild(_) => w().hands(),
                    Land::Snow => &db().u.recruits_snow,
                    Land::Bog => &db().u.recruits_bog,
                    Land::Sand => &db().u.recruits_sand,
                    _ => &db().u.recruits_camp,
                };
                let l = crate::tale::with(l);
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
                let k = g::recover(true);
                toast(if k > 0 { format!("{}. Поранених повернулося: {k}", if night { "Ранок" } else { "Настала ніч" }) } else if night { "Ранок".into() } else { "Настала ніч".into() });
                break;
            }
            4 => mates().await,
            _ => break,
        }
    }
    save_soft();
}

async fn horytsvita() {
    let who = "Горицвіта";
    let st = g().snow;
    if st < 2 {
        say(who, "Із порталу? Тепла в тебе повні очі, отже, {своя~свій}. Я Горицвіта, старша Зимівника. Того, що від нього лишилося.").await;
        say(who, "Князь Морозяр присягнув зберегти Кряж таким, як є. І зберіг: річку, ліс, пів села. Дев'ять зим та сама зима. Усе стоїть. Нічого не дихає.").await;
        say(&g::hero_name(), "Така присяга гірша за зламану.").await;
        say(who, "Він мав добрі наміри. Вони тут усюди лежать, добрі наміри, під снігом. Звільни перевал Хуг і замерзле озеро, тоді дістанемося обсерваторії. Її промені топили лід ще за моєї баби. У мене є люди, крам і звірі, яких ти внизу не {бачила~бачив}.").await;
        gm().snow = 2;
        toast("Нове завдання: Крижана присяга");
        snd::play("page", 1.0);
        changed();
    } else if st == 5 {
        say(who, "Чуєш? Капає. Перша крапля за дев'ять зим.").await;
        say(who, "Трон ще стоїть. Розтопимо. Хай Кряж заживе, як жив: з бідою, з повінню, з болотом по вуха. Я дев'ять зим мрію вилаяти весну.").await;
        gm().lead += 25;
        say(who, "Тече! Дивись, тече! Лідерство +125. Люди підуть за тим, хто приносить калюжі.").await;
        gm().snow = 6;
        snd::play("ok", 1.0);
        changed();
        save_soft();
        open_portals();
        say("Перша крапля", "Кряж відтає. Діти ловлять ротом сніг, а мала Зірка влаштувала змагання: хто далі дихне парою. Приєднайся.").await;
    }
    let line = if g().snow < 6 { "Чим допомогти?" } else { "Весна йде, капітанко." };
    trade(who, line, "Військо Зимівника", &db().u.recruits_snow, "snow").await;
}

async fn elder() {
    let who = "Маркіян";
    let st = g().stage;
    match st {
        0 => {
            say(who, "Ярино?.. Стій. Дай глянути. Ми бачили заграву над заставою. Ми... вже оплакали вас усіх.").await;
            say(&g::hero_name(), "Рано плакали. Я {вивела~вивів} людей. Решта встала з попелу й іде сюди.").await;
            say(who, "Так. Так, звісно. Ти стоїш, отже, й ми стоятимемо. Попільники на Старому хуторі, тримають міст через Вільшу й саму заставу. Якщо їх не спинити, до снігу від Вільшанки лишиться сажа.").await;
            say(&g::hero_name(), "Я {присягала~присягав} боронити ці землі. Скажи, де мої люди.").await;
            say(who, "Богдан Кремінь на майдані, біля стійки зі зброєю. Почни з хутора на сході, там їх найменше. І не дивись, що люди на тебе озираються. То вони... від радості.").await;
            gm().stage = 1;
            toast("Нове завдання: Присяга на попелі");
            snd::play("page", 1.0);
            changed();
        }
        1 | 2 => {
            talk(who, "Хутір на сході, міст на півночі, а за ним застава. Повертайся {живою~живим}, капітанко.", &["Бувай"]).await;
        }
        3 => {
            say(who, "Дим над заставою розвіявся. Ти {зробила~зробив} те, на що ми вже й не сподівалися.").await;
            say(&g::hero_name(), "Воєвода Попелу стояв у моєму обладунку, Маркіяне. З моєю подряпиною на плечі.").await;
            say(who, "Попіл бере, що знайде. Не думай про це. Громада вийшла. Вони хочуть почути присягу. Ту саму, стару. Кажуть, доки хтось її пам'ятає, доти й стоїмо.").await;
            snd::pitched("horn", 0.9, 0.5);
            say(&g::hero_name(), "Стою, доки за мною стоять. Свічу, доки хтось у темряві. Бережу, доки є кого. А решту я забуду, коли впаду. А я не впаду.").await;
            say(who, "Не впадеш... Чуєте, люди? Сьома застава стоїть! Лідерство +100. І ось твій Присяжний знак. Він лежав... він у нас зберігався.").await;
            gm().choice = "order".into();
            gm().lead += 20;
            g::gain("a_oath".into());
            gm().stage = 4;
            snd::play("ok", 1.0);
            wm().keep_yard();
            open_portals();
            changed();
            save_soft();
            say("Сьома застава знову твоя", "Хутір, міст і застава вільні. Люди розбирають попіл, і писар Овсій чекає, що накажеш будувати. А тобі не дає спокою одне: брама Сьомої. Вона не зламана. Глянь на неї зблизька.").await;
        }
        _ => {
            let t = if g().dawn > 1 { "Весілля восени! Ти {перша~перший} у списку гостей. Гуска теж запрошена, не питай." } else { "Вільшанка спить спокійно. Завдяки тобі." };
            talk(who, t, &["Бувай"]).await;
        }
    }
}

// ---------- бої ----------
fn back(id: &str) {
    let to = w().retreat(id, p().pos());
    pm().place(to);
}
/// Ярина {перетнула~перетнув} межу бою.
pub async fn enter(id: Id) {
    if crate::tale::early(&id) {
        say(&g::hero_name(), "Сюди ще рано. Спершу треба зрозуміти, з ким і за що я б'юся.").await;
        back(&id);
        return;
    }
    crate::tale::before(&id).await;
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
    if id == "d_gate" {
        if g().sand < 4 {
            say(&g::hero_name(), "У брамі стоїть вогонь. Не горить, а саме стоїть, як вартовий. Соломія казала про п'ять чаш на сході.").await;
            back(&id);
        } else {
            assault(["d_gate", "d_wyrm", "d_queen"], ["Брама наша. Нагорі щось велике розправило крила.", "Жаровій упав. Далі тільки вогнище. І вона."]).await;
        }
        return;
    }
    if id == "s_wall" {
        if g().snow < 4 {
            say(&g::hero_name(), "Браму затисла крига завтовшки з воза. Мечем тут не впоратися. Горицвіта казала про промені.").await;
            back(&id);
        } else {
            assault(["s_wall", "s_yard", "s_throne"], ["Брама наша! Не спинятися, у дворі нас уже чекають.", "Двір узято. Лишилася тераса. Він там сам обрав, де стояти."]).await;
        }
        return;
    }
    if !compare(id).await {
        back(&id);
        return;
    }
    p().store();
    prepare(id).await;
    loop {
        let r = fight(id).await;
        if r.win {
            reward(id, &r).await;
            return;
        }
        // за поразку нічого не дають: слабшому радимо спершу пошукати ворога по силі
        let again = screens::result(false, id, &[], &[], &[], &[], 0, 0, false).await;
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
    for (i, Squad(id, n, x, way)) in g().army.iter().enumerate() {
        let k = left.iter().find(|q| q.0 == i as i32).map_or(0, |q| q.1);
        if k < *n {
            lost.push(Squad(*id, n - k, *x, *way));
        }
        if k > 0 {
            army.push(Squad(*id, k, *x, *way));
        }
    }
    (army, lost)
}
/// Штурм: три бої поспіль, втрати й мана переходять далі.
async fn assault(ids: [&'static str; 3], words: [&'static str; 2]) {
    let was = g().army.clone();
    let mut fell: Map<i32> = Map::new();
    let mut sick = vec![];
    p().store();
    SIEGE.set(None);
    let list: [Id; 3] = ids.map(Id::new);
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
                screens::result(false, *id, &[], &[], &[], &[], 0, 0, false).await;
                spend().await;
                save_soft();
            } else if i > 0 {
                toast("Штурм перервано. Брама знову зачинилася");
            }
            changed();
            back(ids[0]);
            return;
        }
        SIEGE.set(Some(r.mana));
        if i < 2 {
            let (army, lost) = count(&r.left);
            // на легкій складності всі втрати штурму теж лише поранені
            let part = g::WOUNDED[g().diff.clamp(0, 2) as usize];
            for Squad(q, n, x, way) in lost {
                if part >= 1.0 {
                    sick.push((q, n, x, way, g::now() + g::REST));
                } else {
                    *fell.entry(q).or_insert(0) += n;
                }
            }
            gm().army = army;
            changed();
            talk(&g::hero_name(), words[i], &["Уперед!"]).await;
        }
    }
    SIEGE.set(None);
    for id in &list[..2] {
        gm().won.push(*id);
        wm().clear_site(*id);
        let b = db::battle(id);
        let pay = (b.gold as f32 * db::HARD[g().diff.clamp(0, 2) as usize].3) as i32;
        gm().gold += pay;
        g::add_xp(b.xp);
        crate::deeds::add("wins", 1);
    }
    reward(list[2], &r).await;
    for (id, n) in fell {
        *gm().fallen.entry(id).or_insert(0) += n;
    }
    gm().hurt.extend(sick);
    wm().gate_state();
    wm().fire_gate();
    save_soft();
}
/// Нагорода за перемогу й рух завдань.
async fn reward(id: Id, r: &Outcome) {
    let b = db::battle(&id);
    let (army, lost) = count(&r.left);
    // хто повернувся, той несе вже менше
    let first = !won(&id);
    let gold = (b.gold as f32 * if first { 1.0 } else { 0.5 } * (1.0 + g::stat("spoils") as f32 / 100.0) * db::HARD[g().diff.clamp(0, 2) as usize].3) as i32;
    let xp = (b.xp as f32 * if first { 1.0 } else { 0.5 } * (1.0 + g::skp("d_learn"))) as i32;
    // «Перша допомога» ставить частину полеглих на ноги одразу
    let aid = g::skp("d_aid") + 0.1 * g::keep("clinic") as f32;
    let saved: Vec<(Id, i32, i32, i32)> = lost.iter().map(|q| (q.0, (q.1 as f32 * aid).round() as i32, q.2, q.3)).filter(|q| q.1 > 0).collect();
    crate::deeds::add("wins", 1);
    if lost.is_empty() && r.rounds > 0 {
        crate::deeds::add("flaw", 1);
    }
    if g().diff == 2 {
        crate::deeds::add("hard", 1);
    }
    // решту втрат ділимо: одних лише поранено, інших не повернути без грошей
    let part = g::WOUNDED[g().diff.clamp(0, 2) as usize];
    let due = g::now() + g::REST;
    let hurt: Vec<(Id, i32, i32, i32, f32)> = lost.iter().zip(lost.iter().map(|q| saved.iter().find(|s| s.0 == q.0 && s.3 == q.3).map_or(0, |s| s.1))).map(|(q, s)| (q.0, ((q.1 - s) as f32 * part).ceil() as i32, q.2, q.3, due)).filter(|q| q.1 > 0).collect();
    let more = if g::rank_of("d_fame") > 0 { 2 } else { 1 };
    let lead = g::stat("lead");
    {
        let mut s = gm();
        s.army = army;
        s.fallen.clear();
        for Squad(q, n, ..) in &lost {
            *s.fallen.entry(*q).or_insert(0) += n;
        }
        s.gold += gold;
        if !b.night && !s.won.contains(&id) {
            s.won.push(id);
        }
        // у вербувальників з'являються нові люди
        for (k, n) in s.stock.iter_mut() {
            // нових приходить стільки, щоб поповнити загін під твоє лідерство
            let u = db::unit(k);
            let full = (lead / 5 / u.lead.max(1)).clamp(1, db::most(k));
            *n = (*n + more * ((full as f32 * [0.0, 0.3, 0.3, 0.34, 0.4, 0.4][u.tier.clamp(0, 5) as usize]).ceil() as i32)).min(full * if u.tier > 4 { 2 } else { 6 }).max(*n);
        }
    }
    wm().clear_site(id);
    snd::play("ok", 1.0);
    if let Some(l) = b.loot.filter(|_| first) {
        g::gain(l);
    }
    if first && b.gems > 0 {
        gm().gems += b.gems;
    }
    for q in &saved {
        g::join(q.0, q.1, q.2, q.3);
        if let Some(n) = gm().fallen.get_mut(&q.0) {
            *n -= q.1;
        }
    }
    for q in &hurt {
        if let Some(n) = gm().fallen.get_mut(&q.0) {
            *n -= q.1;
        }
    }
    gm().hurt.extend(hurt.iter().copied());
    gm().fallen.retain(|_, n| *n > 0);
    let up = g::drill_army(xp);
    let back: Vec<(Id, i32)> = saved.iter().map(|q| (q.0, q.1)).collect();
    screens::result(true, id, &lost, &back, &hurt.iter().map(|q| (q.0, q.1)).collect::<Vec<_>>(), &up, gold, xp, first).await;
    if !hurt.is_empty() {
        crate::teach::first("hurt").await;
    }
    if !up.is_empty() {
        screens::ways().await;
    }
    g::add_xp(xp);
    spend().await;
    let n = crate::pet::reward();
    if let Some(id) = g().pet.filter(|q| crate::pet::level(q) < crate::pet::TOP) {
        toast(format!("{}: досвід +{n}", crate::pet::def(&id).name));
    }
    let grew = crate::pet::learn(n);
    if let Some(l) = grew {
        let d = crate::pet::def(&g().pet.unwrap());
        snd::play("magic", 0.8);
        let new = crate::pet::OPEN.iter().position(|q| *q == l).and_then(|k| d.acts.get(k)).map(|a| db().m.acts[a].name.clone()).or_else(|| crate::pet::gifts(&g().pet.unwrap()).iter().find(|q| q.0 == l).map(|q| q.2.to_string())).map_or(String::new(), |t| format!(" Нове вміння: «{t}»"));
        toast(format!("{} підріс: рівень {l}, {}.{new}", d.name, crate::pet::age(l)));
        pet_way().await;
        pet_path().await;
    }
    let st = g().clone();
    match id.s() {
        "d_queen" => {
            g::gain("x_scale".into());
            gm().sand = 5;
            toast("Знайдено: Луска Жаровія. Жарина опустила меч, підійди до вогнища");
        }
        x if x.starts_with("d_") => {
            if st.sand == 2 && won("d_salt") && won("d_glass") {
                let done = found("bowls");
                gm().sand = if done { 4 } else { 3 };
                toast(if done { "Завіса в брамі вже згасла. Час для штурму" } else { "Шлях до вартових вогнів вільний. Вони на сході" });
            }
        }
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
        x if x.starts_with("a_") => toast("Сторожі більше немає. Підійди до вівтаря"),
        x if x.starts_with("q_") || x.starts_with("hunt_") || x.starts_with("reg_") => {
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
        _ if st.stage == 2 && st.land == "home" => toast(format!("Місце вільне: {} із 3", ["farm", "bridge", "fort"].iter().filter(|w| won(w)).count())),
        _ => {}
    }
    changed();
    save_soft();
    crate::tale::fought(&id).await;
    crate::tale::news().await;
}
