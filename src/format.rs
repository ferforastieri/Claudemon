pub fn type_label(kind: &str) -> String {
    let normalized = kind.to_lowercase();
    let label = match normalized.as_str() {
        "normal" => "Normal",
        "fire" => "Fogo",
        "water" => "Água",
        "electric" => "Elétrico",
        "grass" => "Planta",
        "ice" => "Gelo",
        "fighting" => "Lutador",
        "poison" => "Veneno",
        "ground" => "Terra",
        "flying" => "Voador",
        "psychic" => "Psíquico",
        "bug" => "Inseto",
        "rock" => "Pedra",
        "ghost" => "Fantasma",
        "dragon" => "Dragão",
        "dark" => "Sombrio",
        "steel" => "Aço",
        "fairy" => "Fada",
        "colorless" => "Incolor",
        "lightning" => "Elétrico",
        _ => return title_case(kind),
    };

    label.to_string()
}

pub fn type_class(kind: &str) -> String {
    match kind.to_lowercase().as_str() {
        "normal" => "bg-stone-400/15 text-stone-200 ring-stone-300/25",
        "fire" => "bg-orange-500/15 text-orange-200 ring-orange-400/30",
        "water" => "bg-sky-500/15 text-sky-200 ring-sky-400/30",
        "electric" | "lightning" => "bg-yellow-400/15 text-yellow-200 ring-yellow-300/30",
        "grass" => "bg-emerald-500/15 text-emerald-200 ring-emerald-400/30",
        "ice" => "bg-cyan-400/15 text-cyan-100 ring-cyan-300/30",
        "fighting" => "bg-red-500/15 text-red-200 ring-red-400/30",
        "poison" => "bg-fuchsia-500/15 text-fuchsia-200 ring-fuchsia-400/30",
        "ground" => "bg-amber-600/15 text-amber-200 ring-amber-500/30",
        "flying" => "bg-indigo-400/15 text-indigo-200 ring-indigo-300/30",
        "psychic" => "bg-pink-500/15 text-pink-200 ring-pink-400/30",
        "bug" => "bg-lime-500/15 text-lime-200 ring-lime-400/30",
        "rock" => "bg-yellow-700/15 text-yellow-200 ring-yellow-600/30",
        "ghost" => "bg-violet-500/15 text-violet-200 ring-violet-400/30",
        "dragon" => "bg-blue-500/15 text-blue-200 ring-blue-400/30",
        "dark" => "bg-slate-600/25 text-slate-200 ring-slate-500/40",
        "steel" | "colorless" => "bg-slate-400/15 text-slate-200 ring-slate-300/30",
        "fairy" => "bg-rose-400/15 text-rose-200 ring-rose-300/30",
        _ => "bg-stone-400/15 text-stone-200 ring-stone-300/25",
    }
    .to_string()
}

pub fn stat_label(stat: &str) -> String {
    let label = match stat.to_lowercase().as_str() {
        "hp" => "HP",
        "attack" | "atk" => "Ataque",
        "defense" | "def" => "Defesa",
        "special-attack" | "spa" => "Ataque Esp.",
        "special-defense" | "spd" => "Defesa Esp.",
        "speed" | "spe" => "Velocidade",
        _ => return title_case(stat),
    };

    label.to_string()
}

pub fn title_case(value: &str) -> String {
    value
        .split(['-', '_', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn pokemon_number(id: u32) -> String {
    format!("#{id:03}")
}

pub fn stat_percent(value: u32) -> u32 {
    ((value as f64 / 180.0) * 100.0).round().min(100.0) as u32
}

pub fn format_number(value: f64, decimals: usize) -> String {
    let negative = value.is_sign_negative();
    let absolute = value.abs();
    let formatted = format!("{absolute:.decimals$}");
    let (whole, fraction) = match formatted.split_once('.') {
        Some((whole, fraction)) => (whole.to_string(), Some(fraction.to_string())),
        None => (formatted, None),
    };
    let mut grouped = String::new();
    let chars: Vec<char> = whole.chars().collect();
    for (index, ch) in chars.iter().enumerate() {
        if index > 0 && (chars.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(*ch);
    }
    let sign = if negative { "-" } else { "" };
    match fraction {
        Some(fraction) => format!("{sign}{grouped},{fraction}"),
        None => format!("{sign}{grouped}"),
    }
}

pub fn format_money(value: Option<f64>, currency: &str) -> Option<String> {
    let amount = value?;
    let symbol = if currency.eq_ignore_ascii_case("EUR") {
        "€"
    } else {
        "US$"
    };
    Some(format!("{symbol} {}", format_number(amount, 2)))
}

pub fn format_money_value(amount: f64, currency: &str) -> String {
    format_money(Some(amount), currency).unwrap_or_default()
}

pub fn format_date(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }

    let date = trimmed.get(..10)?;
    let mut parts = date.split('-');
    let year = parts.next()?;
    let month = parts.next()?.parse::<usize>().ok()?;
    let day = parts.next()?.parse::<u32>().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let month_label = match month {
        1 => "jan.",
        2 => "fev.",
        3 => "mar.",
        4 => "abr.",
        5 => "mai.",
        6 => "jun.",
        7 => "jul.",
        8 => "ago.",
        9 => "set.",
        10 => "out.",
        11 => "nov.",
        12 => "dez.",
        _ => return None,
    };

    Some(format!("{day:02} {month_label} {year}"))
}

pub fn format_month(month: &str) -> String {
    let Some((year, month_number)) = month.split_once('-') else {
        return month.to_string();
    };
    let label = match month_number {
        "01" => "janeiro",
        "02" => "fevereiro",
        "03" => "março",
        "04" => "abril",
        "05" => "maio",
        "06" => "junho",
        "07" => "julho",
        "08" => "agosto",
        "09" => "setembro",
        "10" => "outubro",
        "11" => "novembro",
        "12" => "dezembro",
        _ => month_number,
    };

    format!("{label} de {year}")
}

pub fn format_competition_label(format: &str) -> String {
    if let Some(rest) = format.strip_prefix("gen") {
        let digits = rest.chars().take_while(char::is_ascii_digit).collect::<String>();
        if !digits.is_empty() {
            let suffix = &rest[digits.len()..];
            return format!("Gen {digits} {}", suffix.to_uppercase());
        }
    }

    format.to_string()
}

pub fn format_delta(delta: Option<f64>) -> Option<String> {
    let delta = delta?;
    let sign = if delta > 0.0 { "+" } else { "" };

    Some(format!("{sign}{:.2} p.p.", delta))
}

pub fn plain_text(value: Option<&str>) -> Option<String> {
    let value = value?;
    let mut text = String::new();
    let mut in_tag = false;
    for ch in value.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let text = text
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if text.is_empty() { None } else { Some(text) }
}
