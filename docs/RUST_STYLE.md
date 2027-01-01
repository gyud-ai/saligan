# Rust style guide

These rules apply to all Rust code in Saligan, whether a person or an AI writes it.

The examples are made up. Most are about a parcel service, and none come from Saligan itself. They're short, so they leave out things that real code needs, such as documentation and error messages.

## Design

### Domain-driven design

Use ports and adapters where one piece of logic has to work with different implementations, so the logic is never repeated.

**Don't** repeat a rule for each database:

```rust
fn save_to_sqlite(grams: u32) -> bool {
    if grams > 20_000 {
        return false;
    }
    // ... write to SQLite
    true
}

fn save_to_postgres(grams: u32) -> bool {
    if grams > 20_000 {
        return false;
    }
    // ... write to PostgreSQL
    true
}
```

**Do** write the rule once, and give each database an adapter:

```rust
struct Parcel {
    grams: u32,
}

enum AcceptError<E> {
    TooHeavy,
    Store(E),
}

// The port. SQLite, PostgreSQL and the in-memory test store each implement it.
trait ParcelStore {
    type Error;
    fn save(&mut self, parcel: &Parcel) -> Result<(), Self::Error>;
}

fn accept<S: ParcelStore>(store: &mut S, parcel: &Parcel) -> Result<(), AcceptError<S::Error>> {
    if parcel.grams > 20_000 {
        return Err(AcceptError::TooHeavy);
    }
    store.save(parcel).map_err(AcceptError::Store)
}
```

### Types carry the design

Use Rust's type system to carry the domain design. Where it guards a real rule, make mistakes fail to compile. The rules under [Types](#types) show how.

### Keep rules apart from the outside world

Rules don't read the clock, database or network themselves. They're given what they need.

**Don't** read the clock inside a rule. A test can't control the answer:

```rust
use std::time::SystemTime;

fn is_late(due: SystemTime) -> bool {
    SystemTime::now() > due
}
```

**Do** pass the time in:

```rust
use std::time::SystemTime;

fn is_late(due: SystemTime, now: SystemTime) -> bool {
    now > due
}
```

### Keep async at the edges

Only the network, server and database adapters may be async. Rules are plain functions that get what they need and return an answer. Plain functions are easier to test and to prove, and host applications can use them without our choice of async runtime.

**Don't** make a rule async because the data it needs comes from outside:

```rust
trait Scale {
    async fn grams(&self) -> u32;
}

async fn price<S: Scale>(scale: &S) -> u32 {
    let grams = scale.grams().await;
    100 + grams / 100
}
```

**Do** fetch the data at the edge, and pass it to a plain rule:

```rust
trait Scale {
    async fn grams(&self) -> u32;
}

// The rule.
fn price(grams: u32) -> u32 {
    100 + grams / 100
}

// The edge.
async fn quote<S: Scale>(scale: &S) -> u32 {
    let grams = scale.grams().await;
    price(grams)
}
```

In code that is async:

- **Don't block.** Slow work, such as SQLite calls or heavy signing, goes on a separate thread.
- **Don't hold a lock across an `.await`.** It can stall or deadlock other work.
- **Expect to be cancelled at any `.await`.** A dropped connection can stop a function halfway. Put a step that must finish whole in one database transaction, so that it happens completely or not at all.

## Types

### Newtypes for value objects

Give a value its own type instead of a plain integer or string. Check it once, when it's created, so it stays valid for as long as it has that type.

**Don't** use plain integers. This mix-up compiles:

```rust
fn assign(parcel: u64, courier: u64) {
    println!("parcel {parcel} goes to courier {courier}");
}

let parcel = 7;
let courier = 42;
assign(courier, parcel); // Wrong way round, and nobody notices.
```

**Do** give each value its own type. The same mix-up doesn't compile:

```rust,compile_fail,E0308
struct ParcelId(u64);
struct CourierId(u64);

fn assign(parcel: ParcelId, courier: CourierId) {
    println!("parcel {} goes to courier {}", parcel.0, courier.0);
}

assign(CourierId(42), ParcelId(7)); // Doesn't compile.
```

**Do** check the value when it's created, and keep the field private:

```rust
pub struct Weight(u32);

pub struct TooHeavy;

impl Weight {
    pub const MAX_GRAMS: u32 = 20_000;

    pub fn from_grams(grams: u32) -> Result<Self, TooHeavy> {
        if grams > Self::MAX_GRAMS {
            return Err(TooHeavy);
        }
        Ok(Self(grams))
    }

    pub fn grams(&self) -> u32 {
        self.0
    }
}
```

### Typestate first

Where only some steps are reachable in some states, try typestate first, so that a step that isn't allowed there doesn't compile. Use something else, such as a check while running, only where typestate is awkward to use, counterintuitive or not possible. Dynamic dispatch doesn't rule it out, because a trait can be implemented only for the states that allow a step.

**Don't** find out while the program runs that a step isn't allowed:

```rust
struct Parcel {
    shipped: bool,
}

impl Parcel {
    fn deliver(&self) -> Result<(), &'static str> {
        if !self.shipped {
            return Err("not shipped yet");
        }
        Ok(())
    }
}
```

**Do** give each state its own type, with only the steps it allows:

```rust
struct Packed;

struct Shipped {
    tracking: u64,
}

struct Parcel<State> {
    id: u64,
    state: State,
}

struct Delivered {
    id: u64,
    tracking: u64,
}

impl Parcel<Packed> {
    fn ship(self, tracking: u64) -> Parcel<Shipped> {
        Parcel { id: self.id, state: Shipped { tracking } }
    }
}

impl Parcel<Shipped> {
    fn deliver(self) -> Delivered {
        Delivered { id: self.id, tracking: self.state.tracking }
    }
}

let parcel = Parcel { id: 7, state: Packed };
let delivered = parcel.ship(1001).deliver();
// `parcel.deliver()` before `ship` wouldn't compile.
```

**When a type parameter holds no data.** Prefer states that carry their own data, such as `Shipped` above. An empty state such as `Packed` can be stored as it is. Use `PhantomData` when a type parameter exists only for the compiler, such as one ID type shared by many things. This is advice, not a rule: with only a few IDs, separate newtypes are simpler.

```rust
use std::marker::PhantomData;

struct Id<T> {
    number: u64,
    kind: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    fn new(number: u64) -> Self {
        Self { number, kind: PhantomData }
    }
}

struct Parcel;
struct Van;

fn load(parcel: Id<Parcel>, van: Id<Van>) {
    println!("parcel {} goes in van {}", parcel.number, van.number);
}

load(Id::<Parcel>::new(7), Id::<Van>::new(3));
// `load` with an `Id<Van>` first wouldn't compile.
```

Write `PhantomData<fn() -> T>` here, not `PhantomData<T>`. With `PhantomData<T>`, the compiler treats the ID as if it held a `T`, so an ID can't be sent to another thread if a `T` can't.

### Generics first

Prefer generics to dynamic dispatch, and keep dynamic dispatch to where it's really needed.

**Don't** use `dyn` when the type is known while compiling:

```rust
trait Tariff {
    fn price(&self, grams: u32) -> u32;
}

fn quote(tariff: &dyn Tariff, grams: u32) -> u32 {
    tariff.price(grams)
}
```

**Do** use a generic:

```rust
trait Tariff {
    fn price(&self, grams: u32) -> u32;
}

fn quote<T: Tariff>(tariff: &T, grams: u32) -> u32 {
    tariff.price(grams)
}
```

**Do** use `dyn` when the types are known only while the program runs. For example, people can install their own filters in a photo editor, so the editor can't know them all when it's built:

```rust
trait Filter {
    fn apply(&self, pixels: &mut [u8]);
}

struct Editor {
    installed: Vec<Box<dyn Filter>>,
}

impl Editor {
    fn apply_all(&self, pixels: &mut [u8]) {
        for filter in &self.installed {
            filter.apply(pixels);
        }
    }
}
```

If you know every choice when you write the code, such as the file formats the editor can save, use an enum instead.

### Permission as a type

An action needs a value that only the permission check can create, and the value says how far the access reaches.

**Don't** rely on every caller to check first:

```rust
struct User {
    is_manager: bool,
}

// Anyone can call this and forget to look at `is_manager`.
fn cancel_parcel(parcel: u64) {
    println!("cancelled {parcel}");
}
```

**Do** ask for proof that the check was made:

```rust
mod permission {
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct DepotId(pub u64);

    pub struct User {
        pub manages: Option<DepotId>,
    }

    // The field is private, so only `check` can create a permit.
    pub struct CancelPermit {
        depot: DepotId,
    }

    impl CancelPermit {
        pub fn check(user: &User, depot: DepotId) -> Option<Self> {
            (user.manages == Some(depot)).then_some(Self { depot })
        }

        pub fn depot(&self) -> DepotId {
            self.depot
        }
    }
}

use permission::{CancelPermit, DepotId};

struct Parcel {
    depot: DepotId,
    cancelled: bool,
}

struct OtherDepot;

// The permit reaches one depot only.
fn cancel(permit: &CancelPermit, parcel: &mut Parcel) -> Result<(), OtherDepot> {
    if parcel.depot != permit.depot() {
        return Err(OtherDepot);
    }
    parcel.cancelled = true;
    Ok(())
}
```

### Enums with no catch-all

Each state carries only its own data, and matches name every case, so that a new state makes the compiler list every place that has to handle it.

**Don't** keep data that belongs to only some states, or use `_`:

```rust
enum Status {
    Packed,
    Shipped,
    Lost,
}

struct Parcel {
    status: Status,
    tracking: Option<u64>, // Means something only when shipped.
}

fn label(parcel: &Parcel) -> &'static str {
    match parcel.status {
        Status::Shipped => "on its way",
        _ => "at the depot", // Wrong for `Lost`, and the compiler says nothing.
    }
}
```

**Do** put the data in the state that needs it, and name every case:

```rust
enum Parcel {
    Packed,
    Shipped { tracking: u64 },
    Lost { last_seen: String },
}

fn label(parcel: &Parcel) -> String {
    match parcel {
        Parcel::Packed => "at the depot".to_owned(),
        Parcel::Shipped { tracking } => format!("on its way, number {tracking}"),
        Parcel::Lost { last_seen } => format!("lost, last seen in {last_seen}"),
    }
}
```

### Check at the border

Turn files, saved data and messages into proper types once, on the way in.

**Don't** pass raw text around and check it again in each place:

```rust
fn price(grams: &str) -> Option<u32> {
    let grams: u32 = grams.parse().ok()?;
    Some(grams / 100)
}

fn needs_two_people(grams: &str) -> Option<bool> {
    let grams: u32 = grams.parse().ok()?;
    Some(grams > 15_000)
}
```

**Do** check it once. Everything after that takes the proper type:

```rust
use std::str::FromStr;

struct Weight(u32);

enum WeightError {
    NotANumber,
    TooHeavy,
}

impl FromStr for Weight {
    type Err = WeightError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let grams: u32 = text.parse().map_err(|_| WeightError::NotANumber)?;
        if grams > 20_000 {
            return Err(WeightError::TooHeavy);
        }
        Ok(Self(grams))
    }
}

fn price(weight: &Weight) -> u32 {
    weight.0 / 100
}

fn needs_two_people(weight: &Weight) -> bool {
    weight.0 > 15_000
}
```

## Errors

### Errors as types

Each part lists the ways it can fail. Each error has one canonical name inside the program. Use `thiserror` for our own error types. Use `anyhow` only for start-up, scripts and tools.

**Don't** return text. A caller can't tell the errors apart safely:

```rust
fn ship(grams: u32, address: &str) -> Result<(), String> {
    if address.is_empty() {
        return Err("no address".to_owned());
    }
    if grams > 20_000 {
        return Err(format!("{grams} g is too heavy"));
    }
    Ok(())
}
```

**Do** name each way it can fail:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum ShipError {
    #[error("the parcel has no address")]
    NoAddress,
    #[error("the parcel weighs {grams} g, which is too heavy")]
    TooHeavy { grams: u32 },
}

fn ship(grams: u32, address: &str) -> Result<(), ShipError> {
    if address.is_empty() {
        return Err(ShipError::NoAddress);
    }
    if grams > 20_000 {
        return Err(ShipError::TooHeavy { grams });
    }
    Ok(())
}
```

### Never use `unwrap`

Prefer destructuring, such as `let ... else` or `match`. Use `expect` only where it really can't fail.

**Don't** crash on something that can happen:

```rust
fn first_line(label: &str) -> &str {
    label.lines().next().unwrap() // Crashes on an empty label.
}
```

**Do** handle the other case:

```rust
struct EmptyLabel;

fn first_line(label: &str) -> Result<&str, EmptyLabel> {
    let Some(line) = label.lines().next() else {
        return Err(EmptyLabel);
    };
    Ok(line)
}
```

**Do** say why it can't fail, where you use `expect`:

```rust
use std::num::NonZeroU32;

const PARCELS_PER_BAG: NonZeroU32 = NonZeroU32::new(12).expect("12 isn't zero");
```

## Tests

How we test, model and prove the code is in the [testing style guide](TESTING_STYLE.md).

## Versions

Use the latest stable versions of Rust and every library.
