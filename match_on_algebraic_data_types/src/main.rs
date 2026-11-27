#[allow(dead_code)]
use crate::Shape::UnitCircle;

// Shapes
enum Shape {
    UnitCircle,
    Rectangle(f32, f32),
    Triangle { sidelength: f32 },
}

// Color elements:
enum Color {
    Transparent,
    Black,
    White,
    Rgb(u8, u8, u8),
    Hsl {
        hue: f32,
        saturation: f32,
        lightness: f32,
    },
    Cmyk {
        cyan: f32,
        magenta: f32,
        yellow: f32,
        key: f32,
    },
    ByTemperature {
        temperature: TemperatureDescription,
        brightness: f32,
    },
}

// used for the Color::ByTemperature variant.
enum TemperatureDescription {
    Kelvin(f32),
    Celsius(f32),
    Fahrenheit(f32),
}

fn describe_colored_shapes(color: &Color, shape: &Shape) -> String {
    match (color, shape) {
        (Color::Transparent, _) => "Something we cannot see anyway, so we don't care.".into(),
        (Color::Black, Shape::UnitCircle) => "A black disc with radius 1.".into(),
        (Color::Rgb(r, g, b), Shape::UnitCircle) if r == g && r == b => {
            (format!("a grey unit circle.")).into()
        }
        (Color::Rgb(_, _, blue), Shape::Triangle { sidelength: _ }) => (format!(
            "a triangle circle with with the green value {}. (We don't care about red and green).",
            blue
        ))
        .into(),
        (
            Color::ByTemperature {
                temperature: temp,
                brightness: _,
            },
            Shape::Triangle { sidelength: side },
        ) => {
            let proper_temperaturematch: f32 = match temp {
                TemperatureDescription::Kelvin(value) => *value,
                TemperatureDescription::Celsius(value) => 273.15 + value,
                TemperatureDescription::Fahrenheit(_) => panic!("Use _proper_ units please!"), // we don't care for stupid units,
            };
            if proper_temperaturematch < 2800.0 {
                format!("a warm glowing triangle")
            } else {
                format!("a very hot glowing triangle width side length {}", side)
            }
        }
        _ => "".into(),
    }
}

fn main() {
    // definitions are "let <variable name>: type_definition = <instantiation>"
    // We can omitt type_definitions if the compiler can figure them out itself.
    let my_colored_shapes: Vec<(Color, Shape)> = vec![
        (Color::Transparent, Shape::Rectangle(123.0, 321.0)),
        (Color::Black, Shape::UnitCircle),
        (Color::Rgb(10, 10, 10), Shape::UnitCircle),
        (
            Color::ByTemperature {
                temperature: TemperatureDescription::Kelvin(2800.0),
                brightness: 0.8,
            },
            Shape::Triangle { sidelength: 1.0 },
        ),
    ];

    // we build a vector of Strings by iterating over our vector of tuples and mapping each to a String.
    // Finally we collect everything into a Vec<String>.
    let colored_shape_descriptions: Vec<String> = my_colored_shapes
        .iter()
        .map(|(c, s)| describe_colored_shapes(c, s))
        .collect::<Vec<String>>();

    println!();
    println!("shapes that we collected:");

    for (i, description) in colored_shape_descriptions.iter().enumerate() {
        println!("- {}: {}", i + 1, description);
    }
}
