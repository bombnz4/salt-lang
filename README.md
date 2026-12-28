# Salt-lang

# Experimental, WIP language designed to be similar to Rust but with camelCase syntax and Luau adaption features.

# Why?
Unlike `roblox-ts`, `roblox-cs` or `loom`, this language is designed to give users pretty and useful syntax **without** sacrificing performance.
Usually, syntax like this comes at a performance loss (such as):

# How?
The main goal for this project is **performance**.

We achieve that by performing extreme optimisations on compile-time. We take your written code and inline as much as possible.
This way, we can perform optimisations with inlined values (that are safe to inline) such as:

```lua
local WALK_SPEED = 16

-- ... somewhere later in the code

humanoid.WalkSpeed = WALK_SPEED * factor
```

can be optimized to

```lua
humanoid.WalkSpeed = 16 * factor
```
simply by inlining `WALK_SPEED`. This also applies for functions and function ungrouping:

```lua
local function sizeof<T>(e: T): number
    local t = typeof(e)

    if t == "string" then return #e end
    if t == "number" then return NUM_BOUNDS(e) end

    return math.huge
end

print(sizeof("Hello world!"))
```

can be optimized to

```lua
print((function<T>(e: T)
    local t = typeof(e)

    if t == "string" then return #e end
    if t == "number" then return NUM_BOUNDS(e) end

    return math.huge
end)("Hello world!"))
```

and further to

```lua
local a1, a1_passed = nil, false
local t = typeof(e)

if t == "string" then a1, a1_passed = #e, true end
if t == "number" then a1, a1_passed = NUM_BOUNDS(e), true end

if a1_passed == false then
    a1 = math.huge
end

print(a1)
```

```rs
let bits = "Hello world!".toBitsSequence();
```

```lua
-- ... string module defined here

local bits = String.new("Hello world!"):toBitsSequence();
```

This transpilation constructs a new `String` (useless because Luau has `string` already) and calls a method of that table. Our goal here is to have something like this:
```rs
// Snippet of the toBitsSequence definition in Salt:
#[inline]
pub fn toBitsSequence(self) {
    let bits = [];

    for i in self.len() {
        let byte = self.byte(i);

        for j in 7..0 {
            let bit = bit32::extract(byte, j, 1);
            bits.insert(bit);
        }
    }

    bits
}
```

```lua
local bits = (function(a1)
    local bits = {};

    for i = 1, #a1 do
        local byte = a1:byte(i);

        for j = 7, 0, -1 do
            local bit = bit32.extract(byte, j, 1);
            table.insert(bits, bit);
        end
    end

    return bits;
end)("Hello world!");
```

and the destructured form:

```lua
local a1 = "Hello world!";
local bits = {};

for i = 1, #a1 do
    local byte = a1:byte(i);

    for j = 7, 0, -1 do
        local bit = bit32.extract(byte, j, 1);
        table.insert(bits, bit);
    end
end
```

# Syntax and transpilation results:

```rs
// Services
let RunService = game.GetService("RunService");
let UserInputService = game.GetService("UserInputService");
let Players = game.GetService("Players");

fn handleInput(player: Option<Player>) {
    if !player.isSome() {
        return;
    }

    player.CharacterAdded.Connect(fn(character: Model) {
        let tag = Instance::new("StringValue");

        tag.Value = "PLAYER";
        
        match character.Name {
            Some(name: string) => tag.Name = name,
            None => {
                tag.Name = "Unknown";
                tag.SetAttribute("IsUnknown", true);
            }
        }
    });
}

pub fn main() {
    Players.PlayerAdded.Connect(handleInput);
}
```

roughly transpiles to:

```lua
local RunService = game:GetService("RunService");
local UserInputService = game:GetService("UserInputService");
local Players = game:GetService("Players");

local function handleInput(player: Player)
    if not (player ~= nil) then
        return;
    end

    player.CharacterAdded:Connect(function(character: Model)
        local tag = Instance.new("Tag");

        tag.Value = "PLAYER";

        local _name = character.Name;
        if _name ~= nil then
            tag.Name = _name;
        else
            tag.Name = "Unknown";
            tag:SetAttribute("IsUnknown", true);
        end
    end);
end

Players.PlayerAdded:Connect(handleInput);
```

# Class definitions (mix of structs and `impl`s):

```rs
pub struct Person {
    age: number,
    name: string,
}

impl Person {
    // First argument is called a `self` receiver argument and it has to be
    // the first argument specified.
    fn getGreeting(self) {
        string::format("Hey, I'm %s and I'm %d year old.", self.name, self.age)
    }

    // Prints the greeting message.
    // 
    // This function has the `public` visibility attribute meaning that it can be called
    // outside of functions that borrow `self`.
    pub fn greet(self) {
        print(self.getGreeting())
    }

    pub fn new(name: string, age: number) -> Self {
        Self {
            name,
            age,
        }
    }
}

fn main() {
    // You can initiate structs that have a public `new` method and return `Self` using the `new` keyword.
    let james = new Person("James", 24);

    // The `::new` initation path works aswell!
    let cathy = Person::new("Cathy", 25);

    // Struct initiations cannot have the `new` keyword
    // let invalid = new Person { name: "invalid", age: 24 }; // Error: cannot use `new` on a non-struct-initiator expression.
    //                                                        // This expression "Person { ... }" does not require the `new` keyword.
    let dorothy = Person { name: "Dorothy", 20 };

    // Each struct has their methods working.
    james.greet(); // OK
    cathy.greet(); // OK
    dorothy.greet();  // OK
}
```

Transpiles to:

```lua
export type Person = {
    age: number,
    name: string,
}

local Person = {}

Person.__index = Person

-- First argument is called a `self` receiver argument and it has to be
-- the first argument specified.
function Person.getGreeting(self: Person)
    return string.format("Hey, I'm %s and I'm %d year old.", self.name, self.age)
end

-- Prints the greeting message.
-- 
-- This function has the `public` visibility attribute meaning that it can be called
-- outside of functions that borrow `self`.
function Person.greet(self: Person)
    print(self:getGreeting())
end

function Person.new(name: string, age: number)
    return setmetatable({
        name = name,
        age = age,
    }, Person)
end

local function main()
    -- You can initiate structs that have a public `new` method and return `Self` using the `new` keyword.
    local james = Person.new("James", 24)

    -- The `::new` initation path works aswell!
    local cathy = Person.new("Cathy", 25)

    -- Struct initiations cannot have the `new` keyword
    -- let invalid = new Person { name: "invalid", age: 24 }; // Error: cannot use `new` on a non-struct-initiator expression.
    --                                                        // This expression "Person { ... }" does not require the `new` keyword.
    local dorothy = setmetatable({ name: "Dorothy", 20 }, Person)

    -- Each struct has their methods working.
    james:greet()
    cathy:greet()
    dorothy:greet()
end
```

This language is designed for backends and where performance is critical. It aims to provide performance and efficiency as light as Luau / native
while extending Luau's capabilities and giving users syntax they are already familiar with (Rust).

# Why not code in Luau?
This is a very good question, and the reality is that Luau's language features are limited to a certain degree, and this aims to fix that.
Users have to often reinvent the wheel because Luau is missing vital features:

```lua
local Players = game:GetService("Players")

local function mapAndFilter<T>(t: { T }, f: (T) -> T?)
    local result: { T } = {}

    for _, elem in ipairs(t) do
        table.insert(result, f(elem))
    end

    return result
end

local players = mapAndFilter(workspace.Players:GetChildren(), function(player: Instance)
    if not player:IsA("Model") then
        return nil
    end

    return Players:GetPlayerFromCharacter(player)
end)
```

which gets very tedious especially for large codebases, and this fixes it by introducing **natively-compiled libraries** that integrate
into your code at compile-time (which means no requires, no struct initiations in the code and no extra performance loss!)

```rs

const PLAYERS = game.getService("Players")

...
let players = workspace.Players.getChildren().iter().mapAndFilter(fn(player: Instance) -> Option<Player> {
    if !player.isA("Model") {
        return None;
    }

    PLAYERS.getPlayerFromCharacter(player)
})
```

This is equivelant to the Lua code sample (in terms of performance) above while reducing the amount of code needed to be written.
`iter` (`Iterator<V>`), `Option<V>` all compile natively because they can be attributed with an `#[inline]` attribute.