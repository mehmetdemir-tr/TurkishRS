## TurkishRS Syntax & Sentence Patterns

### 1. Imports & Conditional Compilation

| TurkishRS Pattern | Standard Rust Equivalent | Description |
| :--- | :--- | :--- |
| `<crate> kütüphanesinden <mod> modülünden <item>'i kullan.` | `use crate::mod::item;` | Imports a specific item from a module. |
| `<crate> kütüphanesinden <mod> modülünü kullan.` | `use crate::mod;` | Imports an entire module. |
| `sadece unix sistemlerde` | `#[cfg(unix)]` | Compiles the following item only on Unix/Linux systems. |
| `sadece windows sistemlerde` | `#[cfg(windows)]` | Compiles the following item only on Windows systems. |

### 2. Functions, Structs & Code Blocks

| TurkishRS Pattern | Standard Rust Equivalent | Description |
| :--- | :--- | :--- |
| `ana fonksiyonunu tanımla` | `fn main() {` | Defines the main entry point of the program. |
| `<p1> <type> ve <p2> <type> parametreleriyle <type> döndüren <name> fonksiyonunu tanımla` | `fn name(p1: type, p2: type) -> type {` | Defines a function with parameters and a return type. |
| `yapı <Name> basla` | `struct Name {` | Starts a new `struct` definition. |
| `<type> olarak <field_name>` | `field_name: type,` | Declares a field inside a `struct`. |
| `<value> değerini döndür.` | `return value;` | Returns a value from a function. |
| `bitir` | `}` | Closes an open block (function, loop, conditional, or struct). |

### 3. Variables, I/O & File System

| TurkishRS Pattern | Standard Rust Equivalent | Description |
| :--- | :--- | :--- |
| `<name> adında <val> değerinde değişken oluştur.` | `let name = val;` | Declares an immutable variable. |
| `<name> adında <val> değerinde değiştirilebilir değişken oluştur.` | `let mut name = val;` | Declares a mutable variable. |
| `<name> değerini <new_val> yap.` | `name = new_val;` | Assigns a new value to a mutable variable. |
| `<name> değerini <amount> artır.` | `name += amount;` | Increments a numeric variable by the given amount. |
| `kullanıcıdan <name> adında metin oku.` | `io::stdin().read_line(...)` | Reads user input from standard input (`stdin`). |
| `"<text>" yazdır.` | `println!("<text>");` | Prints formatted text to standard output (`stdout`). |
| `"<text>" hata yazdır.` | `eprintln!("<text>");` | Prints formatted text to standard error (`stderr`). |
| `"<dir>" adında klasör oluştur.` | `fs::create_dir_all(...)` | Creates a directory and any missing parent directories. |
| `"<file>" dosyasına <content> yaz.` | `fs::write(...)` | Writes content to a file. |
| `"<file>" dosyasını <var> adında oku.` | `let var = fs::read_to_string(...)` | Reads the contents of a file into a `String` variable. |

### 4. Control Flow, Loops & Vectors (`Vec`)

| TurkishRS Pattern | Standard Rust Equivalent | Description |
| :--- | :--- | :--- |
| `eğer <lhs> <rhs>'ten büyükse` / `küçükse` / `eşitse` | `if lhs > rhs {` | Starts a conditional `if` block (`>`, `<`, `==`). |
| `değilse eğer <condition>` | `} else if ... {` | Starts an `else if` branch. |
| `yoksa` *(or `bitir yoksa`)* | `} else {` | Starts an `else` fallback branch. |
| `<start>'den <end>'e kadar <var> ile dön` | `for var in start..end {` | Loops over a numeric range. |
| `<lhs> <rhs>'dan küçükken dön` | `while lhs < rhs {` | Loops while the condition remains true. |
| `<name> adında dizi oluştur.` | `let mut name = Vec::new();` | Creates a new growable vector (`Vec`). |
| `<vec> dizisine <item> ekle.` | `vec.push(item);` | Appends an element to a vector. |
| `<vec> dizisindeki her <item> için dön` | `for item in &vec {` | Iterates over elements in a vector. |

### 5. Data Types

| TurkishRS Type | Standard Rust Equivalent | Description |
| :--- | :--- | :--- |
| `tamsayı` / `tamsayi` | `i32` | 32-bit signed integer |
| `büyük_tamsayı` | `i64` | 64-bit signed integer |
| `imzasız` / `imzasiz` | `u32` | 32-bit unsigned integer |
| `boyut` | `usize` | Pointer-sized unsigned integer |
| `ondalık` / `ondalik` | `f64` | 64-bit floating-point number |
| `mantıksal` / `mantiksal` | `bool` | Boolean (`doğru` = `true`, `yanlış` = `false`) |
| `Metin` / `metin` | `String` / `&str` | Owned string and string slice |
| `Yol` / `yol` | `PathBuf` / `&Path` | Owned and borrowed file system paths |
| `Dizi<T>` | `Vec<T>` | Generic growable array (`Vec`) |
| `Secenek<T>` | `Option<T>` | Optional value (`Option`) |

---