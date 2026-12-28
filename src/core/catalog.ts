import type { ModDefinition } from "./types";

const TOP_PORTS_CAPS = "VODKA · Darner · LARP · Victory";

/**
 * Mod catalog displayed in Wiiz (unified ordered list on a single page).
 */
export const MODS: ModDefinition[] = [
  {
    id: "wiiz-menu",
    category: "core",
    name: { en: "Menu", ar: "المنيو" },
    tagline: {
      en: "Vehicles, weather, teleport & wardrobe control",
      ar: "تعديل السيارات، الطقس، التنقل السريع، والملابس",
    },
    description: {
      en: "Full in-game control at any time: spawn and customize vehicles, change weather and time, teleport anywhere on the map, boost fitness levels, access the full wardrobe, and place objects.",
      ar: "قائمة شاملة للتحكم الكامل باللعبة في أي وقت: استدعاء وتعديل السيارات، تغيير الطقس والوقت، التنقل الفوري بالخريطة، رفع اللياقة، خزانة الملابس الكاملة، وبناء المشاهد وإضافة الأغراض.",
    },
    artwork: "/mod-art/menu.webp",
    artPosition: "50% 52%",
    heroArtPosition: "50% 55%",
    bundled: true,
    customizable: true,
    accent: "orange",
    stats: [
      { value: { en: "F4", ar: "F4" }, label: { en: "Open menu", ar: "فتح القائمة" }, kind: "shortcut" },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-localization",
    category: "core",
    name: { en: "Arabic Localization", ar: "التعريب" },
    tagline: {
      en: "Custom per-section Arabic translation & 4 fonts",
      ar: "تعريب مخصّص لكل قسم باللعبة مع 4 خطوط عربية",
    },
    description: {
      en: "Translates GTA VI into Arabic with clean right-to-left layout. Translate the entire game or customize 8 sections independently (dialogues, street talk, missions, menus, cars, weapons, clothes, and phone) with 4 Arabic fonts.",
      ar: "يعرّب اللعبة بالكامل مع تنسيق عربي سليم من اليمين لليسار، مع إمكانية تعريب كل اللعبة أو تخصيص 8 أقسام بشكل مستقل (الحوارات، كلام الشارع، المهمات، القوائم، السيارات، الأسلحة، الملابس، الجوال) واختيار الخط المناسب.",
    },
    artwork: "/mod-art/localization.webp",
    artPosition: "48% 28%",
    heroArtPosition: "48% 30%",
    bundled: true,
    customizable: true,
    accent: "sky",
    stats: [
      { value: { en: "568K+", ar: "+568 ألف" }, label: { en: "Translated strings", ar: "نص مترجم" } },
      { value: { en: "4 Fonts", ar: "4 خطوط" }, label: { en: "+ Custom font import", ar: "+ إمكانية إضافة خط خاص" } },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "gitc-uplift",
    category: "core",
    name: { en: "Frame Generation", ar: "فريم جنريشن" },
    tagline: {
      en: "Boosts frame rates, smoothness & lighting",
      ar: "رفع الفريمات وتنعيم الحركة وتحسين الإضاءة",
    },
    description: {
      en: "Multiplies frame rates for smoother gameplay and faster responsiveness, with optional lighting and visual detail enhancements tailored to your graphics card.",
      ar: "يضاعف معدل الإطارات للحصول على لعب أكثر سلاسة واستجابة أسرع، مع خيار تحسين الإضاءة والتفاصيل البصرية وضبط مستوى الأداء والجودة حسب كرت الشاشة.",
    },
    artwork: "/mod-art/dlss5.webp",
    artPosition: "50% 48%",
    heroArtPosition: "50% 46%",
    bundled: false,
    customizable: true,
    accent: "emerald",
    stats: [
      {
        value: { en: "Insert", ar: "Insert" },
        label: {
          en: "Open settings in-game · R toggles FPS counter",
          ar: "فتح الإعدادات داخل اللعبة · زر R لعداد الفريمات",
        },
        kind: "home_key",
      },
      {
        value: { en: "3x Frames", ar: "فريمات 3x" },
        label: {
          en: "Smooth frame boost with low latency",
          ar: "مضاعفة فريمات سلسة مع استجابة سريعة",
        },
      },
    ],
  },
  {
    id: "wiiz-cars",
    category: "core",
    name: { en: "Cars", ar: "السيارات" },
    tagline: {
      en: "Replace in-game vehicles with custom cars",
      ar: "استبدال سيارات اللعبة بسيارات حقيقية ومخصصة",
    },
    description: {
      en: "Replace GTA VI vehicles with custom real-world cars featuring real lighting, shadows, reflections, and paint — easily add, toggle, and manage your cars from the launcher.",
      ar: "يتيح لك إضافة واستبدال سيارات اللعبة بسيارات جديدة وحقيقية بنفس إضاءة وظلال وانعكاسات اللعبة، مع إمكانية تفعيل أو تعطيل كل سيارة وإدارتها بسهولة من اللانشر.",
    },
    artwork: "/mod-art/cars.webp",
    artPosition: "42% 58%",
    heroArtPosition: "42% 55%",
    bundled: false,
    customizable: true,
    accent: "violet",
    stats: [
      {
        value: { en: "Real Cars", ar: "سيارات حقيقية" },
        label: {
          en: "Real lighting, shadows, reflections & paint",
          ar: "إضاءة وظلال وانعكاسات وصبغ حقيقي",
        },
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-character-editor",
    category: "gameplay",
    name: { en: "Outfit Editor", ar: "محرر الأزياء" },
    tagline: {
      en: "Every outfit, brand, hair, tattoo & 2,600+ characters",
      ar: "جميع الأزياء والماركات والشعر والوشوم وأكثر من 2,600 شخصية",
    },
    description: {
      en: "Complete in-game Arabic outfit editor and character switcher: live preview while scrolling across 20 categories and 95 brands, smart clothing layering, auto-focus studio camera, hair, beards, tattoos, makeup, skin tones, and 2,600+ playable characters & animals with persistent saving.",
      ar: "محرر أزياء ومبدّل شخصيات عربي متكامل داخل اللعبة: معاينة فورية أثناء التصفح عبر 20 تصنيفاً و95 ماركة، تراكب ذكي للملابس، كاميرا استوديو تلقائية لكل جزء من الجسم، الشعر واللحى والوشوم والمكياج وألوان البشرة، والتحوّل لأكثر من 2,600 شخصية وحيوان مع حفظ المظهر تلقائياً.",
    },
    artwork: "/mod-art/character-editor.webp",
    artPosition: "55% 42%",
    heroArtPosition: "55% 40%",
    bundled: true,
    customizable: true,
    accent: "orange",
    stats: [
      {
        value: { en: "F6", ar: "F6" },
        label: { en: "Open outfit editor", ar: "فتح محرر الأزياء" },
        kind: "character_editor_controls",
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-pandamart",
    category: "gameplay",
    name: { en: "Haraj & IKEA", ar: "حراج وايكيا" },
    tagline: {
      en: "Vehicles, homes, guards, pets & IKEA furniture",
      ar: "شراء مركبات ومنازل وحراس وحيوانات وأثاث ايكيا",
    },
    description: {
      en: "Haraj and IKEA apps right on your phone: buy vehicles and luxury homes, hire bodyguards, call a chauffeur, helicopter, or medical pickup, adopt pets, and furnish your rooms from IKEA.",
      ar: "تطبيقا حراج وايكيا داخل جوال اللعبة: اشترِ المركبات والمنازل الفاخرة، وظّف حراساً شخصيين، اطلب السائق الخاص أو المروحية أو الإسعاف الخاص، اقتنِ حيوانات أليفة، وأثّث منزلك من ايكيا.",
    },
    artwork: "/mod-art/pandamart.webp",
    artPosition: "50% 55%",
    heroArtPosition: "50% 55%",
    bundled: true,
    customizable: true,
    accent: "sky",
    stats: [
      {
        value: { en: "Controls", ar: "التحكم" },
        label: { en: "Open from phone", ar: "الفتح من الجوال" },
        kind: "pandamart_controls",
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-rent",
    category: "gameplay",
    name: { en: "Rent Mod", ar: "العقارات والإيجار" },
    tagline: {
      en: "Buy 500+ shops & properties for daily rent",
      ar: "شراء أكثر من 500 محل وعقار بدخل يومي",
    },
    description: {
      en: "Buy and manage over 500 homes and shops across the map from your phone, earn automatic daily rent in your account, and reclaim businesses raided by rival gangs.",
      ar: "اشترِ أكثر من 500 منزل ومحل ومشروع في أنحاء الخريطة من جوالك، اجمع إيجاراً يومياً تلقائياً في حسابك، ودافع عن محلاتك واستعدها عندما تستولي عليها العصابات.",
    },
    artwork: "/mod-art/rent.webp",
    artPosition: "46% 48%",
    heroArtPosition: "46% 48%",
    bundled: true,
    customizable: true,
    accent: "orange",
    stats: [
      {
        value: { en: "Controls", ar: "التحكم" },
        label: { en: "Open from phone", ar: "الفتح من الجوال" },
        kind: "rent_controls",
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-hustling",
    category: "gameplay",
    name: { en: "Black Market", ar: "بلاك ماركت" },
    tagline: {
      en: "Street dealing, labs, crews & turf wars",
      ar: "تجارة الشوارع والأوكار والمختبرات وحروب العصابات",
    },
    description: {
      en: "Build your underground network: take client orders via the Black Market app, buy trap houses and run labs, hire crews, import shipments through the port, and take over rival gang turfs.",
      ar: "ابنِ شبكتك الخاصة في المدينة: استقبل طلبات الزبائن من تطبيق بلاك ماركت، اشترِ الأوكار وجهّز المختبرات، وظّف طواقم للعمل والتوزيع، استورد البضاعة عبر الميناء وسيطر على أحياء العصابات.",
    },
    artwork: "/mod-art/hustling.webp",
    artPosition: "50% 42%",
    heroArtPosition: "50% 40%",
    bundled: true,
    customizable: true,
    accent: "emerald",
    stats: [
      {
        value: { en: "Controls", ar: "التحكم" },
        label: { en: "Open from phone", ar: "الفتح من الجوال" },
        kind: "hustling_controls",
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-contractor",
    category: "gameplay",
    name: { en: "Phantom", ar: "فانتوم" },
    tagline: {
      en: "Hitman contracts, disguises & stealth bonuses",
      ar: "عقود اغتيال سرية وتنكّر ومكافآت صامتة",
    },
    description: {
      en: "Accept assassination contracts through the Phantom app: gather intel on targets, steal disguises to slip past guards, complete silent bonus challenges, and climb the ranks.",
      ar: "تولَّ عقود اغتيال خاصة عبر تطبيق فانتوم: اجمع المعلومات عن الأهداف، تنكّر بملابس الشخصيات للتسلل دون كشفك، نفّذ المهمة بهدوء لرفع تقييمك ومكافآتك وتدرّج في الرتب.",
    },
    artwork: "/mod-art/contractor.webp",
    artPosition: "44% 35%",
    heroArtPosition: "44% 35%",
    bundled: true,
    customizable: true,
    accent: "violet",
    stats: [
      {
        value: { en: "Controls", ar: "التحكم" },
        label: { en: "Open from phone", ar: "الفتح من الجوال" },
        kind: "contractor_controls",
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-police",
    category: "gameplay",
    name: { en: "Police", ar: "الشرطة" },
    tagline: {
      en: "Police patrols, live radio, callouts & chases",
      ar: "دوريات شرطة ولاسلكي وبلاغات ومطاردات حية",
    },
    description: {
      en: "Go on duty as an officer with a live dispatch radio, patrol computer, and plate radar: respond to live callouts, run traffic stops, chase suspects, arrest them, and book them at the station.",
      ar: "ابدأ مناوبتك كضابط شرطة مع جهاز لاسلكي وكمبيوتر دورية وفحص للوحات السيارات، استجب للبلاغات الحية، أوقف المركبات المخالفة، طارد المشتبه بهم واقبض عليهم وأودعهم السجن.",
    },
    artwork: "/mod-art/police.webp",
    artPosition: "46% 45%",
    heroArtPosition: "46% 45%",
    bundled: false,
    customizable: true,
    accent: "sky",
    stats: [
      {
        value: { en: "Controls", ar: "التحكم" },
        label: { en: "Open radio", ar: "فتح اللاسلكي" },
        kind: "police_controls",
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
  {
    id: "wiiz-discord-rpc",
    category: "core",
    name: { en: "Discord Status", ar: "حالة ديسكورد" },
    tagline: {
      en: "Shows your live area, street & time on Discord",
      ar: "عرض موقعك والشارع والوقت الحالي في ديسكورد",
    },
    description: {
      en: "Automatically displays your live neighborhood, building, street, and in-game clock on your Discord profile while you play, running quietly in the background with zero performance impact.",
      ar: "يعرض حالتك المباشرة في ديسكورد أثناء اللعب تلقائياً مع اسم الحي والمبنى والشارع وساعة اللعبة الحالية، ويعمل بهدوء في الخلفية بدون أي تأثير على أداء اللعبة.",
    },
    artwork: "/mod-art/discord-rpc.webp",
    artPosition: "50% 50%",
    heroArtPosition: "50% 50%",
    bundled: true,
    customizable: false,
    accent: "violet",
    stats: [
      {
        value: { en: "Auto Sync", ar: "مزامنة تلقائية" },
        label: {
          en: "Updates automatically while Discord is open",
          ar: "يتحدث تلقائياً أثناء فتح تطبيق ديسكورد",
        },
      },
      {
        value: { en: "Top ports", ar: "أشهر البورتات" },
        label: { en: TOP_PORTS_CAPS, ar: TOP_PORTS_CAPS },
        kind: "ports",
      },
    ],
  },
];

export const getMod = (id: string) => MODS.find((m) => m.id === id);
