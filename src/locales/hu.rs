use fake::faker::address::raw::*;
use fake::{Dummy, Rng};
use fake::locales::Data;
use fake::rand::seq::SliceRandom;

#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct HU;

impl Data for HU {
    // Hungarian first names, source: https://www.nyilvantarto.hu/hu/statisztikak
    const NAME_FIRST_NAME:  &'static [&'static str] = &[
        "László", "István", "József", "Zoltán", "János", "Gábor", "Attila", "Sándor", "Tamás", "Péter", "Ferenc", "Zsolt", "Tibor", "Csaba", "András", "Balázs", "Imre", "Dávid", "György", "Dániel", "Ádám", "Lajos", "Róbert", "Bence", "Krisztián", "Máté", "Gyula", "Mihály", "Norbert", "Károly", "Béla", "Miklós", "Levente", "Gergő", "Roland", "Márk", "Szabolcs", "Bálint", "Richárd", "Ákos", "Gergely", "Pál", "Dominik", "Viktor", "Milán", "Kristóf", "Marcell", "Márton", "Antal", "Patrik", "Áron", "Árpád", "Martin", "Botond", "Barnabás", "Olivér", "Zsombor", "Géza", "Zalán", "Noel", "Mátyás", "Benedek", "Alex", "Erik", "Kálmán", "Jenő", "Nándor", "Kornél", "Szilárd", "Endre", "Ernő", "Kevin", "Benjámin", "Vilmos", "Dezső", "Benett", "Dénes", "Vince", "Adrián", "Nimród", "Hunor", "Bertalan", "Ottó", "Ábel", "Zétény", "Bendegúz", "Csongor", "Albert", "Rudolf", "Ervin", "Krisztofer", "Soma", "Arnold", "Andor", "Iván", "Zsigmond", "Ármin", "Barna", "Szilveszter", "Benjamin",
        "Mária", "Erzsébet", "Katalin", "Éva", "Ilona", "Anna", "Zsuzsanna", "Andrea", "Judit", "Ágnes", "Ildikó", "Erika", "Krisztina", "Margit", "Mónika", "Julianna", "Eszter", "Szilvia", "Gabriella", "Edit", "Viktória", "Anita", "Irén", "Anikó", "Magdolna", "Tímea", "Márta", "Dóra", "Zsófia", "Tünde", "Ibolya", "Alexandra", "Nóra", "Piroska", "Klára", "Réka", "Csilla", "Veronika", "Nikolett", "Rozália", "Vivien", "Adrienn", "Melinda", "Boglárka", "Hanna", "Beáta", "Renáta", "Barbara", "Petra", "Enikő", "Marianna", "Bernadett", "Rita", "Brigitta", "Edina", "Noémi", "Hajnalka", "Fanni", "Gizella", "Orsolya", "Gyöngyi", "Laura", "Lilla", "Terézia", "Lili", "Kitti", "Luca", "Annamária", "Emma", "Emese", "Nikoletta", "Valéria", "Dorina", "Jázmin", "Kinga", "Borbála", "Sára", "Klaudia", "Jolán", "Anett", "Bianka", "Zita", "Etelka", "Gréta", "Beatrix", "Zsanett", "Júlia", "Aranka", "Csenge", "Teréz", "Diána", "Rebeka", "Izabella", "Zoé", "Róza", "Henrietta", "Dorottya", "Regina", "Flóra", "Virág"
    ];
    // Hungarian last names, source: https://www.nyilvantarto.hu/hu/statisztikak
    const NAME_LAST_NAME:  &'static [&'static str] = &[
        "Nagy", "Kovács", "Tóth", "Szabó", "Horváth", "Varga", "Kiss", "Molnár", "Németh", "Balogh", "Farkas", "Lakatos", "Papp", "Takács", "Juhász", "Oláh", "Mészáros", "Simon", "Rácz", "Fekete", "Szilágyi", "Török", "Fehér", "Balázs", "Gál", "Kis", "Szűcs", "Orsós", "Kocsis", "Fodor", "Pintér", "Szalai", "Sipos", "Magyar", "Lukács", "Balog", "Gulyás", "Biró", "Király", "Bogdán", "László", "Jakab", "Katona", "Váradi", "Sándor", "Boros", "Fazekas", "Kelemen", "Orosz", "Antal", "Somogyi", "Fülöp", "Budai", "Veres", "Vincze", "Deák", "Hegedűs", "Pap", "Bálint", "Illés", "Pál", "Vass", "Jónás", "Szőke", "Fábián", "Bodnár", "Lengyel", "Bognár", "Vörös", "Szücs", "Hajdu", "Halász", "Máté", "Székely", "Gáspár", "Kozma", "Pásztor", "Bakos", "Virág", "Dudás", "Major", "Orbán", "Hegedüs", "Barna", "Tamás", "Novák", "Soós", "Nemes", "Pataki", "Balla", "Berki", "Csonka", "Barta", "Mezei", "Péter", "Sárközi", "Borbély", "Faragó", "Kerekes", "Lőrincz"
    ];
    const NAME_TITLE: &'static [&'static str] = &[ "Dr.", "Prof.", "dr."];
    const NAME_TPL:&'static str = "{LastName} {FirstName}";
    const NAME_WITH_TITLE_TPL: &'static str = "{Title} {LastName} {FirstName}";

    const ADDRESS_COUNTRY: &'static [&'static str] = &[ "Magyarország", "Ausztria", "Németország", "Szlovákia", "Románia", "Szerbia", "Horvátország", "Szlovénia", "Ukrajna", "Olaszország", "Svájc", "Csehország", "Lengyelország", "Szlovénia", "Hollandia", "Belgium", "Luxemburg", "Dánia", "Norvégia", "Svédország", "Finnország", "Egyesült Királyság", "Írország", "Portugália", "Spanyolország", "Franciaország", "Monaco", "Andorra", "Görögország", "Törökország", "Oroszország", "Egyesült Államok", "Kanada", "Mexikó", "Brazília", "Argentína", "Chile", "Peru", "Kolumbia", "Venezuela", "Ecuador", "Bolívia", "Paraguay", "Uruguay", "Ausztrália", "Új-Zéland", "Japán", "Kína", "Dél-Korea", "Észak-Korea", "India", "Indonézia", "Malajzia", "Szingapúr", "Thaiföld", "Vietnám", "Fülöp-szigetek", "Malajzia", "Szingapúr" ];
    const ADDRESS_STREET_SUFFIX: &'static [&'static str] = &[ "utca", "út", "tér", "köz", "sétány", "körút", "dűlő", "sor", "lejáró", "park", "erdő", "liget", "rét", "tanya", "dűlő", "szőlő", "halom", "hegy", "domb", "völgy", "patak", "tó", "tengerszoros", "szoros", "sziget", "fok" ];
    const ADDRESS_STATE: &'static [&'static str] = &[ "Budapest", "Pest", "Bács-Kiskun", "Baranya", "Békés", "Borsod-Abaúj-Zemplén", "Csongrád", "Fejér", "Győr-Moson-Sopron", "Hajdú-Bihar", "Heves", "Jász-Nagykun-Szolnok", "Komárom-Esztergom", "Nógrád", "Somogy", "Szabolcs-Szatmár-Bereg", "Tolna", "Vas", "Veszprém", "Zala" ];
    const ADDRESS_STATE_ABBR: &'static [&'static str] = &[ "BPH", "PE", "BK", "BA", "BE", "BZ", "CS", "FE", "GS", "HB", "HE", "JN", "KE", "NO", "SO", "SZ", "TO", "VA", "VE", "ZA" ];
    const ADDRESS_BUILDING_NUMBER_FORMATS: &'static [&'static str] = &["###", "##"];
    const ADDRESS_ZIP_FORMATS: &'static [&'static str] = &[ "####" ];
    const ADDRESS_POSTCODE_FORMATS: &'static [&'static str] = &[ "####" ];

    const COMPANY_SUFFIX: &'static [&'static str] = &[ "Kft.", "Zrt.", "Bt.", "Nyrt." ];
    const COMPANY_NAME_TPLS: &'static [&'static str] = &["{Name_1} {Suffix}", "{Name_1} és {Name_2} {Suffix}", "{Name_1} és fia {Suffix}", "{Name_1} és Társai {Suffix}", "{Name_1} Társaság {Suffix}"];
    const COMPANY_INDUSTRY: &'static [&'static str] = &[ "IT", "Pénzügy", "Gyártás", "Kereskedelem", "Közszolgáltatás", "Egészségügy", "Oktatás", "Kutatás", "Művészet", "Sport", "Szórakozás", "Turizmus", "Élelmiszeripar", "Mezőgazdaság", "Környezetvédelem", "Energetika", "Közlekedés", "Ingatlan", "Média", "Telekommunikáció", "Biztonság", "Jog", "Mérnöki", "Építőipar" ];
    const COMPANY_PROFESSION: &'static [&'static str] = &[ "tanár", "orvos", "mérnök", "könyvelő", "ügyvéd", "eladó", "pincér", "sofőr", "rendőr", "tűzoltó", "közgazdász", "informatikus", "zenész", "festő", "színész", "író", "újságíró", "sportoló", "futár", "kertész", "ápoló", "villanyszerelő", "asztalos", "fodrász", "építész" ];

    const INTERNET_FREE_EMAIL_PROVIDER: &'static [&'static str] = &[ "gmail.com", "yahoo.com", "hotmail.com", "freemail.hu", "citromail.hu", "vipmail.hu", "indamail.hu" ];
    const INTERNET_DOMAIN_SUFFIX: &'static [&'static str] = &["com", "info", "net", "org", "io", "hu"];

    const PHONE_NUMBER_FORMATS: &'static [&'static str] = &[ "+36-##-###-###"];
    const PHONE_CELL_NUMBER_FORMATS: &'static [&'static str] = &[ "+36-1-###-####", "+36-30-###-####", "+36-20-###-####", "+36-70-###-####" ];

    const CURRENCY_NAME: &'static [&'static str] = &[ "forint", "euró", "dollár", "font", "yen" ];

}

// Hungarian city names, source: https://www.ksh.hu/apps/hntr.egyeb?p_lang=HU&p_sablon=LETOLTES
pub const CITY_NAMES: &[&str] = &["Budapest", "Debrecen", "Szeged", "Miskolc", "Pécs", "Győr", "Nyíregyháza", "Kecskemét", "Székesfehérvár", "Szombathely", "Érd", "Szolnok", "Tatabánya", "Sopron", "Kaposvár", "Veszprém", "Zalaegerszeg", "Békéscsaba", "Eger", "Dunakeszi", "Nagykanizsa", "Hódmezővásárhely", "Dunaújváros", "Szigetszentmiklós", "Cegléd", "Mosonmagyaróvár", "Vác", "Baja", "Gödöllő", "Salgótarján", "Ózd", "Szekszárd", "Budaörs", "Hajdúböszörmény", "Esztergom", "Kiskunfélegyháza", "Pápa", "Szentendre", "Gyula", "Gyöngyös", "Ajka", "Kiskunhalas", "Jászberény", "Orosháza", "Szentes", "Gyál", "Siófok", "Kazincbarcika", "Hajdúszoboszló", "Dunaharaszti", "Tata", "Nagykőrös", "Göd", "Makó", "Komló", "Vecsés", "Veresegyház", "Fót", "Komárom", "Gyömrő", "Hatvan", "Monor", "Várpalota", "Törökszentmiklós", "Pomáz", "Szigethalom", "Karcag", "Százhalombatta", "Paks", "Oroszlány", "Keszthely", "Dabas", "Békés", "Pécel", "Mohács", "Dombóvár", "Balmazújváros", "Hajdúnánás", "Budakeszi", "Mezőkövesd", "Mezőtúr", "Csongrád", "Biatorbágy", "Mátészalka", "Kisvárda", "Tiszaújváros", "Abony", "Törökbálint", "Pilisvörösvár", "Szarvas", "Kalocsa", "Sárvár", "Hajdúsámson", "Tapolca", "Berettyóújfalu", "Balassagyarmat", "Gárdony", "Albertirsa", "Kistarcsa", "Mór"];
pub struct HungarianCityName(pub CityName<HU>);

impl Dummy<HungarianCityName> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &HungarianCityName, rng: &mut R) -> Self {
        CITY_NAMES.choose(rng).unwrap().to_string()
    }
}
