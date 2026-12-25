//! Сюжет: розмови, завдання, вибори, нагороди за бої.
use crate::battle::Outcome;
use crate::db::{self, Id, Map, db, item};
use crate::g::{self, Squads, changed, found, g, gm, toast, won};
use crate::game::{SIEGE, fight, go_land, spend};
use crate::player::{p, pm, save_soft};
use crate::screens::{self, compare, recruit, say, shop, talk};
use crate::terrain::Land;
use crate::world::{Act, Use, w, wm};
use crate::{rt, snd};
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
        Act::Camp => camp().await,
        Act::Drill => drill().await,
        Act::Lens(k) => {
            wm().turn_lens(k);
            save_soft();
        }
        Act::Gate(to) => {
            if to == "crypt" && g().city < 3 {
                say(db::HERO, "Двері під каплицею тримає туман. Спершу треба звільнити браму й сходи.").await;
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
            gm().gold += gold;
            let mut names = vec![];
            for i in items {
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

async fn find(k: usize, kind: Id) {
    wm().take_find(k);
    let key = format!("{}{k}", w().def.pref);
    gm().found.push(Id::new(&key));
    match kind.s() {
        "sack" => {
            let n = 12 + (k as i32 * 7) % 19;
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
fn step(path: &str) {
    *gm().paths.get_mut(path).unwrap() += 1;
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
                let snow = w().land == Land::Snow;
                recruit("Табір: військо", if snow { &db().u.recruits_snow } else { &db().u.recruits_camp }).await;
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
        say("Кінець третьої частини", &format!("Кряж відтає. Це версія {}, далі буде. Усі землі лишаються відкритими, а вночі на полях знову неспокійно.", db::VERSION)).await;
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
        say(db::HERO, "Туман тут тримає, наче стіна. Без Ліхтаря сходу далі не пройти.").await;
        back(&id);
        return;
    }
    if id == "s_wall" {
        if g().snow < 4 {
            say(db::HERO, "Браму затисла крига завтовшки з воза. Мечем тут не впоратися. Горицвіта казала про промені.").await;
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
        let again = screens::result(false, id, &[], 0).await;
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
    for (i, (id, n)) in g().army.iter().enumerate() {
        let k = left.iter().find(|q| q.0 == i as i32).map_or(0, |q| q.1);
        if k < *n {
            lost.push((*id, n - k));
        }
        if k > 0 {
            army.push((*id, k));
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
                screens::result(false, *id, &[], 0).await;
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
            for (q, n) in lost {
                *fell.entry(q).or_insert(0) += n;
            }
            gm().army = army;
            changed();
            talk(db::HERO, ["Брама наша! Не спинятися, у дворі нас уже чекають.", "Двір узято. Лишилася тераса. Він там сам обрав, де стояти."][i], &["Уперед!"]).await;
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
    let gold = (b.gold as f32 * (if g::has("a1") { 1.25 } else { 1.0 } + g::stat("spoils") as f32 / 100.0)) as i32;
    {
        let mut s = gm();
        s.army = army;
        s.fallen.clear();
        for (q, n) in &lost {
            *s.fallen.entry(*q).or_insert(0) += n;
        }
        s.gold += gold;
        if !b.night {
            s.won.push(id);
        }
        // у вербувальників з'являються нові люди
        for (k, n) in s.stock.iter_mut() {
            *n += match k.s() {
                "reapers" => 8,
                "slingers" | "militia" => 6,
                "foxes" => 5,
                "archers" | "huskies" => 4,
                "healers" | "swords" | "wolves" | "lampers" => 3,
                "runists" | "stags" => 2,
                _ => 1,
            };
        }
    }
    wm().clear_site(id);
    snd::play("ok", 1.0);
    if let Some(l) = b.loot {
        g::gain(l);
    }
    screens::result(true, id, &lost, gold).await;
    g::add_xp(b.xp);
    spend().await;
    let st = g().clone();
    match id.s() {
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
        _ if st.won.len() >= 3 && (st.stage == 1 || st.stage == 2) => {
            gm().stage = 3;
            toast("Попільників розбито. Повернися до старости Маркіяна");
        }
        _ if st.stage == 2 => toast(format!("Місце вільне: {} із 3", st.won.len())),
        _ => {}
    }
    changed();
    save_soft();
}
