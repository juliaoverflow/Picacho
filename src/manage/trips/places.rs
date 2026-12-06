//! Airports and airlines a booking names by code: each airport's city and
//! time zone (so a departure at "08:30" at SFO is put in the calendar at
//! 08:30 in San Francisco, wherever the calendar is read), and the airlines'
//! two-character designators that tell a flight number ("UA 123") from any
//! other run of letters and digits.
//!
//! Only the busiest airports are listed: a code that isn't is still read
//! where a booking writes it plainly (in parentheses after a name, or in a
//! route with an arrow), and its times stay the wall times written.

/// IATA airport codes, with their city and IANA time zone, sorted by code
/// (`airport` searches them).
#[rustfmt::skip]
const AIRPORTS: &[(&str, &str, &str)] = &[
    ("ABQ", "Albuquerque", "America/Denver"),
    ("ACC", "Accra", "Africa/Accra"),
    ("ADD", "Addis Ababa", "Africa/Addis_Ababa"),
    ("ADL", "Adelaide", "Australia/Adelaide"),
    ("AEP", "Buenos Aires", "America/Argentina/Buenos_Aires"),
    ("AGP", "Málaga", "Europe/Madrid"),
    ("AKL", "Auckland", "Pacific/Auckland"),
    ("ALA", "Almaty", "Asia/Almaty"),
    ("ALC", "Alicante", "Europe/Madrid"),
    ("ALG", "Algiers", "Africa/Algiers"),
    ("AMM", "Amman", "Asia/Amman"),
    ("AMS", "Amsterdam", "Europe/Amsterdam"),
    ("ANC", "Anchorage", "America/Anchorage"),
    ("ARN", "Stockholm", "Europe/Stockholm"),
    ("ATH", "Athens", "Europe/Athens"),
    ("ATL", "Atlanta", "America/New_York"),
    ("AUH", "Abu Dhabi", "Asia/Dubai"),
    ("AUS", "Austin", "America/Chicago"),
    ("AYT", "Antalya", "Europe/Istanbul"),
    ("BAH", "Bahrain", "Asia/Bahrain"),
    ("BCN", "Barcelona", "Europe/Madrid"),
    ("BEG", "Belgrade", "Europe/Belgrade"),
    ("BER", "Berlin", "Europe/Berlin"),
    ("BEY", "Beirut", "Asia/Beirut"),
    ("BHX", "Birmingham", "Europe/London"),
    ("BKK", "Bangkok", "Asia/Bangkok"),
    ("BLQ", "Bologna", "Europe/Rome"),
    ("BLR", "Bengaluru", "Asia/Kolkata"),
    ("BNA", "Nashville", "America/Chicago"),
    ("BNE", "Brisbane", "Australia/Brisbane"),
    ("BOG", "Bogotá", "America/Bogota"),
    ("BOM", "Mumbai", "Asia/Kolkata"),
    ("BOS", "Boston", "America/New_York"),
    ("BRS", "Bristol", "Europe/London"),
    ("BRU", "Brussels", "Europe/Brussels"),
    ("BSB", "Brasília", "America/Sao_Paulo"),
    ("BSL", "Basel", "Europe/Zurich"),
    ("BUD", "Budapest", "Europe/Budapest"),
    ("BUR", "Burbank", "America/Los_Angeles"),
    ("BWI", "Baltimore", "America/New_York"),
    ("CAI", "Cairo", "Africa/Cairo"),
    ("CAN", "Guangzhou", "Asia/Shanghai"),
    ("CBR", "Canberra", "Australia/Sydney"),
    ("CCU", "Kolkata", "Asia/Kolkata"),
    ("CDG", "Paris", "Europe/Paris"),
    ("CGH", "São Paulo", "America/Sao_Paulo"),
    ("CGK", "Jakarta", "Asia/Jakarta"),
    ("CGN", "Cologne", "Europe/Berlin"),
    ("CHC", "Christchurch", "Pacific/Auckland"),
    ("CIA", "Rome", "Europe/Rome"),
    ("CJU", "Jeju", "Asia/Seoul"),
    ("CLE", "Cleveland", "America/New_York"),
    ("CLT", "Charlotte", "America/New_York"),
    ("CMB", "Colombo", "Asia/Colombo"),
    ("CMH", "Columbus", "America/New_York"),
    ("CMN", "Casablanca", "Africa/Casablanca"),
    ("CNS", "Cairns", "Australia/Brisbane"),
    ("COK", "Kochi", "Asia/Kolkata"),
    ("CPH", "Copenhagen", "Europe/Copenhagen"),
    ("CPT", "Cape Town", "Africa/Johannesburg"),
    ("CTS", "Sapporo", "Asia/Tokyo"),
    ("CTU", "Chengdu", "Asia/Shanghai"),
    ("CUN", "Cancún", "America/Cancun"),
    ("DAC", "Dhaka", "Asia/Dhaka"),
    ("DAL", "Dallas", "America/Chicago"),
    ("DAR", "Dar es Salaam", "Africa/Dar_es_Salaam"),
    ("DBV", "Dubrovnik", "Europe/Zagreb"),
    ("DCA", "Washington", "America/New_York"),
    ("DEL", "Delhi", "Asia/Kolkata"),
    ("DEN", "Denver", "America/Denver"),
    ("DFW", "Dallas", "America/Chicago"),
    ("DME", "Moscow", "Europe/Moscow"),
    ("DMK", "Bangkok", "Asia/Bangkok"),
    ("DOH", "Doha", "Asia/Qatar"),
    ("DPS", "Denpasar", "Asia/Makassar"),
    ("DTW", "Detroit", "America/Detroit"),
    ("DUB", "Dublin", "Europe/Dublin"),
    ("DUS", "Düsseldorf", "Europe/Berlin"),
    ("DWC", "Dubai", "Asia/Dubai"),
    ("DXB", "Dubai", "Asia/Dubai"),
    ("EDI", "Edinburgh", "Europe/London"),
    ("EVN", "Yerevan", "Asia/Yerevan"),
    ("EWR", "Newark", "America/New_York"),
    ("EZE", "Buenos Aires", "America/Argentina/Buenos_Aires"),
    ("FAO", "Faro", "Europe/Lisbon"),
    ("FCO", "Rome", "Europe/Rome"),
    ("FLL", "Fort Lauderdale", "America/New_York"),
    ("FRA", "Frankfurt", "Europe/Berlin"),
    ("FUK", "Fukuoka", "Asia/Tokyo"),
    ("GDL", "Guadalajara", "America/Mexico_City"),
    ("GIG", "Rio de Janeiro", "America/Sao_Paulo"),
    ("GLA", "Glasgow", "Europe/London"),
    ("GMP", "Seoul", "Asia/Seoul"),
    ("GRU", "São Paulo", "America/Sao_Paulo"),
    ("GVA", "Geneva", "Europe/Zurich"),
    ("GYD", "Baku", "Asia/Baku"),
    ("HAM", "Hamburg", "Europe/Berlin"),
    ("HAN", "Hanoi", "Asia/Ho_Chi_Minh"),
    ("HEL", "Helsinki", "Europe/Helsinki"),
    ("HGH", "Hangzhou", "Asia/Shanghai"),
    ("HKG", "Hong Kong", "Asia/Hong_Kong"),
    ("HKT", "Phuket", "Asia/Bangkok"),
    ("HND", "Tokyo", "Asia/Tokyo"),
    ("HNL", "Honolulu", "Pacific/Honolulu"),
    ("HOU", "Houston", "America/Chicago"),
    ("HYD", "Hyderabad", "Asia/Kolkata"),
    ("IAD", "Washington", "America/New_York"),
    ("IAH", "Houston", "America/Chicago"),
    ("IBZ", "Ibiza", "Europe/Madrid"),
    ("ICN", "Seoul", "Asia/Seoul"),
    ("IND", "Indianapolis", "America/Indiana/Indianapolis"),
    ("ISB", "Islamabad", "Asia/Karachi"),
    ("IST", "Istanbul", "Europe/Istanbul"),
    ("ITM", "Osaka", "Asia/Tokyo"),
    ("JED", "Jeddah", "Asia/Riyadh"),
    ("JFK", "New York", "America/New_York"),
    ("JNB", "Johannesburg", "Africa/Johannesburg"),
    ("KBP", "Kyiv", "Europe/Kyiv"),
    ("KEF", "Reykjavík", "Atlantic/Reykjavik"),
    ("KHI", "Karachi", "Asia/Karachi"),
    ("KIX", "Osaka", "Asia/Tokyo"),
    ("KMG", "Kunming", "Asia/Shanghai"),
    ("KRK", "Kraków", "Europe/Warsaw"),
    ("KTM", "Kathmandu", "Asia/Kathmandu"),
    ("KUL", "Kuala Lumpur", "Asia/Kuala_Lumpur"),
    ("KWI", "Kuwait", "Asia/Kuwait"),
    ("LAS", "Las Vegas", "America/Los_Angeles"),
    ("LAX", "Los Angeles", "America/Los_Angeles"),
    ("LCA", "Larnaca", "Asia/Nicosia"),
    ("LCY", "London", "Europe/London"),
    ("LED", "Saint Petersburg", "Europe/Moscow"),
    ("LGA", "New York", "America/New_York"),
    ("LGW", "London", "Europe/London"),
    ("LHE", "Lahore", "Asia/Karachi"),
    ("LHR", "London", "Europe/London"),
    ("LIM", "Lima", "America/Lima"),
    ("LIN", "Milan", "Europe/Rome"),
    ("LIS", "Lisbon", "Europe/Lisbon"),
    ("LJU", "Ljubljana", "Europe/Ljubljana"),
    ("LOS", "Lagos", "Africa/Lagos"),
    ("LTN", "London", "Europe/London"),
    ("LYS", "Lyon", "Europe/Paris"),
    ("MAA", "Chennai", "Asia/Kolkata"),
    ("MAD", "Madrid", "Europe/Madrid"),
    ("MAN", "Manchester", "Europe/London"),
    ("MBJ", "Montego Bay", "America/Jamaica"),
    ("MCI", "Kansas City", "America/Chicago"),
    ("MCO", "Orlando", "America/New_York"),
    ("MCT", "Muscat", "Asia/Muscat"),
    ("MDW", "Chicago", "America/Chicago"),
    ("MEL", "Melbourne", "Australia/Melbourne"),
    ("MEX", "Mexico City", "America/Mexico_City"),
    ("MFM", "Macau", "Asia/Macau"),
    ("MIA", "Miami", "America/New_York"),
    ("MLA", "Malta", "Europe/Malta"),
    ("MLE", "Malé", "Indian/Maldives"),
    ("MNL", "Manila", "Asia/Manila"),
    ("MRS", "Marseille", "Europe/Paris"),
    ("MSP", "Minneapolis", "America/Chicago"),
    ("MSY", "New Orleans", "America/Chicago"),
    ("MUC", "Munich", "Europe/Berlin"),
    ("MXP", "Milan", "Europe/Rome"),
    ("NAN", "Nadi", "Pacific/Fiji"),
    ("NAP", "Naples", "Europe/Rome"),
    ("NAS", "Nassau", "America/Nassau"),
    ("NBO", "Nairobi", "Africa/Nairobi"),
    ("NCE", "Nice", "Europe/Paris"),
    ("NGO", "Nagoya", "Asia/Tokyo"),
    ("NRT", "Tokyo", "Asia/Tokyo"),
    ("OAK", "Oakland", "America/Los_Angeles"),
    ("OGG", "Kahului", "Pacific/Honolulu"),
    ("OKA", "Okinawa", "Asia/Tokyo"),
    ("OOL", "Gold Coast", "Australia/Brisbane"),
    ("OPO", "Porto", "Europe/Lisbon"),
    ("ORD", "Chicago", "America/Chicago"),
    ("ORY", "Paris", "Europe/Paris"),
    ("OSL", "Oslo", "Europe/Oslo"),
    ("OTP", "Bucharest", "Europe/Bucharest"),
    ("PDX", "Portland", "America/Los_Angeles"),
    ("PEK", "Beijing", "Asia/Shanghai"),
    ("PER", "Perth", "Australia/Perth"),
    ("PHL", "Philadelphia", "America/New_York"),
    ("PHX", "Phoenix", "America/Phoenix"),
    ("PIT", "Pittsburgh", "America/New_York"),
    ("PKX", "Beijing", "Asia/Shanghai"),
    ("PMI", "Palma", "Europe/Madrid"),
    ("PNH", "Phnom Penh", "Asia/Phnom_Penh"),
    ("PPT", "Papeete", "Pacific/Tahiti"),
    ("PRG", "Prague", "Europe/Prague"),
    ("PTY", "Panama City", "America/Panama"),
    ("PUJ", "Punta Cana", "America/Santo_Domingo"),
    ("PUS", "Busan", "Asia/Seoul"),
    ("PVG", "Shanghai", "Asia/Shanghai"),
    ("PVR", "Puerto Vallarta", "America/Mexico_City"),
    ("RAK", "Marrakesh", "Africa/Casablanca"),
    ("RDU", "Raleigh", "America/New_York"),
    ("RGN", "Yangon", "Asia/Yangon"),
    ("RIX", "Riga", "Europe/Riga"),
    ("RUH", "Riyadh", "Asia/Riyadh"),
    ("SAN", "San Diego", "America/Los_Angeles"),
    ("SAT", "San Antonio", "America/Chicago"),
    ("SAW", "Istanbul", "Europe/Istanbul"),
    ("SCL", "Santiago", "America/Santiago"),
    ("SEA", "Seattle", "America/Los_Angeles"),
    ("SFO", "San Francisco", "America/Los_Angeles"),
    ("SGN", "Ho Chi Minh City", "Asia/Ho_Chi_Minh"),
    ("SHA", "Shanghai", "Asia/Shanghai"),
    ("SIN", "Singapore", "Asia/Singapore"),
    ("SJC", "San José", "America/Los_Angeles"),
    ("SJD", "San José del Cabo", "America/Mazatlan"),
    ("SJO", "San José", "America/Costa_Rica"),
    ("SJU", "San Juan", "America/Puerto_Rico"),
    ("SLC", "Salt Lake City", "America/Denver"),
    ("SMF", "Sacramento", "America/Los_Angeles"),
    ("SNA", "Santa Ana", "America/Los_Angeles"),
    ("SOF", "Sofia", "Europe/Sofia"),
    ("SPU", "Split", "Europe/Zagreb"),
    ("STL", "St. Louis", "America/Chicago"),
    ("STN", "London", "Europe/London"),
    ("STR", "Stuttgart", "Europe/Berlin"),
    ("SVO", "Moscow", "Europe/Moscow"),
    ("SYD", "Sydney", "Australia/Sydney"),
    ("SZX", "Shenzhen", "Asia/Shanghai"),
    ("TAS", "Tashkent", "Asia/Tashkent"),
    ("TBS", "Tbilisi", "Asia/Tbilisi"),
    ("TFU", "Chengdu", "Asia/Shanghai"),
    ("TLL", "Tallinn", "Europe/Tallinn"),
    ("TLS", "Toulouse", "Europe/Paris"),
    ("TLV", "Tel Aviv", "Asia/Jerusalem"),
    ("TPA", "Tampa", "America/New_York"),
    ("TPE", "Taipei", "Asia/Taipei"),
    ("TSA", "Taipei", "Asia/Taipei"),
    ("TUN", "Tunis", "Africa/Tunis"),
    ("TUS", "Tucson", "America/Phoenix"),
    ("VCE", "Venice", "Europe/Rome"),
    ("VIE", "Vienna", "Europe/Vienna"),
    ("VNO", "Vilnius", "Europe/Vilnius"),
    ("WAW", "Warsaw", "Europe/Warsaw"),
    ("WLG", "Wellington", "Pacific/Auckland"),
    ("XIY", "Xi'an", "Asia/Shanghai"),
    ("YEG", "Edmonton", "America/Edmonton"),
    ("YHZ", "Halifax", "America/Halifax"),
    ("YOW", "Ottawa", "America/Toronto"),
    ("YUL", "Montréal", "America/Toronto"),
    ("YVR", "Vancouver", "America/Vancouver"),
    ("YWG", "Winnipeg", "America/Winnipeg"),
    ("YYC", "Calgary", "America/Edmonton"),
    ("YYZ", "Toronto", "America/Toronto"),
    ("ZAG", "Zagreb", "Europe/Zagreb"),
    ("ZQN", "Queenstown", "Pacific/Auckland"),
    ("ZRH", "Zurich", "Europe/Zurich"),
];

/// Airlines' IATA designators and names, sorted by designator.
#[rustfmt::skip]
const AIRLINES: &[(&str, &str)] = &[
    ("5J", "Cebu Pacific"), ("6E", "IndiGo"), ("A3", "Aegean Airlines"), ("AA", "American Airlines"),
    ("AC", "Air Canada"), ("AD", "Azul"), ("AF", "Air France"), ("AI", "Air India"),
    ("AK", "AirAsia"), ("AM", "Aeroméxico"), ("AR", "Aerolíneas Argentinas"), ("AS", "Alaska Airlines"),
    ("AT", "Royal Air Maroc"), ("AV", "Avianca"), ("AY", "Finnair"), ("AZ", "ITA Airways"),
    ("B6", "JetBlue"), ("BA", "British Airways"), ("BR", "EVA Air"), ("BT", "airBaltic"),
    ("CA", "Air China"), ("CI", "China Airlines"), ("CM", "Copa Airlines"), ("CX", "Cathay Pacific"),
    ("CZ", "China Southern"), ("D8", "Norwegian"), ("DE", "Condor"), ("DL", "Delta Air Lines"),
    ("DY", "Norwegian"), ("EI", "Aer Lingus"), ("EK", "Emirates"), ("ET", "Ethiopian Airlines"),
    ("EW", "Eurowings"), ("EY", "Etihad Airways"), ("F9", "Frontier Airlines"), ("FI", "Icelandair"),
    ("FJ", "Fiji Airways"), ("FR", "Ryanair"), ("G3", "Gol"), ("G4", "Allegiant Air"),
    ("GA", "Garuda Indonesia"), ("GF", "Gulf Air"), ("HA", "Hawaiian Airlines"), ("HU", "Hainan Airlines"),
    ("IB", "Iberia"), ("JJ", "LATAM Brasil"), ("JL", "Japan Airlines"), ("JQ", "Jetstar"),
    ("KE", "Korean Air"), ("KL", "KLM"), ("KQ", "Kenya Airways"), ("LA", "LATAM Airlines"),
    ("LH", "Lufthansa"), ("LO", "LOT Polish Airlines"), ("LX", "Swiss"), ("LY", "El Al"),
    ("ME", "Middle East Airlines"), ("MH", "Malaysia Airlines"), ("MM", "Peach"), ("MS", "EgyptAir"),
    ("MU", "China Eastern"), ("NH", "ANA"), ("NK", "Spirit Airlines"), ("NZ", "Air New Zealand"),
    ("OS", "Austrian Airlines"), ("OZ", "Asiana Airlines"), ("PC", "Pegasus Airlines"), ("PD", "Porter Airlines"),
    ("PR", "Philippine Airlines"), ("QF", "Qantas"), ("QR", "Qatar Airways"), ("RJ", "Royal Jordanian"),
    ("SA", "South African Airways"), ("SK", "SAS"), ("SN", "Brussels Airlines"), ("SQ", "Singapore Airlines"),
    ("SU", "Aeroflot"), ("SV", "Saudia"), ("SY", "Sun Country Airlines"), ("TG", "Thai Airways"),
    ("TK", "Turkish Airlines"), ("TP", "TAP Air Portugal"), ("TR", "Scoot"), ("TS", "Air Transat"),
    ("U2", "easyJet"), ("UA", "United Airlines"), ("UX", "Air Europa"), ("VA", "Virgin Australia"),
    ("VB", "VivaAerobus"), ("VN", "Vietnam Airlines"), ("VS", "Virgin Atlantic"), ("VY", "Vueling"),
    ("W6", "Wizz Air"), ("WN", "Southwest Airlines"), ("WS", "WestJet"), ("WY", "Oman Air"),
    ("Y4", "Volaris"),
];

/// Uppercase words of three letters that are never taken for an airport
/// outside parentheses: currencies, and words a booking writes in capitals.
/// Some are airports too (SAT, San Antonio; MRS, Marseille): written in
/// parentheses after a name, "San Antonio (SAT)", they are read as such.
#[rustfmt::skip]
pub(super) const NOT_AIRPORTS: &[&str] = &[
    "THE", "AND", "FOR", "YOU", "ARE", "NOT", "ALL", "NEW", "ONE", "TWO", "OUT", "OFF", "VIA",
    "USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "NZD", "MXN", "INR", "PDF", "FAQ", "VAT",
    "TAX", "FEE", "PNR", "REF", "ETA", "ETD", "UTC", "GMT", "CET", "EST", "PST", "PDT", "EDT",
    "CST", "CDT", "MST", "MDT", "BST", "AMP", "NON", "MON", "TUE", "WED", "THU", "FRI", "SAT",
    "SUN", "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    "ROW", "BAG", "MRS", "DRS", "INC", "LTD", "LLC", "APP", "WEB", "URL",
];

/// Two-letter words in capitals that read as an airline's code ("AM 10" is a
/// time's half, "TO 2" a heading's word) unless a flight's label is before
/// them.
pub(super) const AMBIGUOUS_AIRLINES: &[&str] = &["AM", "AS", "AT", "ME", "UK", "TO", "MM"];

/// An airport's city and time zone name, by its IATA code (uppercase).
pub(super) fn airport(code: &str) -> Option<(&'static str, &'static str)> {
    AIRPORTS
        .binary_search_by(|(c, _, _)| (*c).cmp(code))
        .ok()
        .map(|i| (AIRPORTS[i].1, AIRPORTS[i].2))
}

/// The city of an airport, by its IATA code.
pub fn airport_city(code: &str) -> Option<&'static str> {
    airport(code).map(|(city, _)| city)
}

/// The time zone an airport is in, by its IATA code.
pub fn airport_zone(code: &str) -> Option<chrono_tz::Tz> {
    airport(code).and_then(|(_, zone)| zone.parse().ok())
}

/// An airline's name, by its IATA designator (uppercase).
pub(super) fn airline(code: &str) -> Option<&'static str> {
    AIRLINES
        .binary_search_by(|(c, _)| (*c).cmp(code))
        .ok()
        .map(|i| AIRLINES[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_are_sorted_and_their_zones_known() {
        assert!(
            AIRPORTS.windows(2).all(|w| w[0].0 < w[1].0),
            "airports sorted"
        );
        assert!(
            AIRLINES.windows(2).all(|w| w[0].0 < w[1].0),
            "airlines sorted"
        );
        for (code, city, zone) in AIRPORTS {
            assert_eq!(code.len(), 3, "{code}");
            assert!(code.bytes().all(|b| b.is_ascii_uppercase()), "{code}");
            assert!(!city.is_empty());
            assert!(zone.parse::<chrono_tz::Tz>().is_ok(), "{code}: {zone}");
        }
        assert!(NOT_AIRPORTS.iter().all(|w| w.len() == 3));
        for (code, name) in AIRLINES {
            assert_eq!(code.len(), 2, "{code}");
            assert!(!name.is_empty());
        }
        assert_eq!(airport_city("SFO"), Some("San Francisco"));
        assert_eq!(airport_zone("NRT"), Some(chrono_tz::Asia::Tokyo));
        assert_eq!(airline("LH"), Some("Lufthansa"));
        assert_eq!(airline("ZZ"), None);
    }
}
