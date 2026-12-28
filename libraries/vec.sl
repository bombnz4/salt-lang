/// A `Vec<T>` can be defined as an array with extended API and faster performance.
/// It replaces various boilerplate and inlines it natively into this struct and is **only** an array.
/// It cannot be used as a dictionary.
pub struct Vec<T> {
    elems: [T],
}

impl<T> Vec<T> {
    pub fn new() -> Self {
        Self {
            elems: [],
        }
    }

    /// Returns the `n`th position in the array, if it exists.
    /// 
    /// Array indexing starts at 1 here.
    /// ```
    /// // Define our `Vec`
    /// let pets = Vec::from([ "Cat", "Dog" ]);
    /// print(pets.get(1).unwrapOr("No pet in this position..")) // -> "Cat"
    /// ```
    /// This function will return `Some(x)` **if**:
    /// - There is a value at `t[index]`,
    /// - If that value is not nil.
    ///
    /// Otherwise, it will return `None`.
    pub fn get(self, index: number) -> Option<T> {
        let output: Option<T> = None;

        unsafe {
            // unsafe `nil` check since we don't know if the position
            // even exists in the array.
            // `let elem` casts `self.elems[index]` from `*T` into `T`
            // (`*T` is a `nil`able value and cannot exit the unsafe scope.)
            if let elem = self.elems[index] {
                output = Some(elem)
            }
            
            // We can safely exit this block because no unsafe
            // values are brought out of this block.
        }

        output
    }

    /// Pushes an element to the back of the array.
    /// 
    /// ```
    /// // A list of people
    /// let mut people = Vec::from([ "James", "Cynthia", "Robert" ]);
    /// people.push("Andrea"); // Requires `mut` ownership!
    /// print(people.concat().spaced().toString()); // "James Cynthia Robert Andrea"
    /// ```
    pub fn push(mut self, elem: T) {
        table::insert(self.elems, elem)
    }
}

impl<T> From<[T]> for Vec<T> {
    fn from(in: [T]) -> Self {
        Self {
            elems: in,
        }
    }
}