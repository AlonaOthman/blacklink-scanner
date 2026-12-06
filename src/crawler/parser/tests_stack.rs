//! Multi-stack IR composite + golden extract matrix + depth regression tests.
//!
//! #2132: former monolith split into composite + depth bands for maintainability.
//! This module is the **single registration surface** (`mod tests_stack` in parser).
//! Submodules hold the actual `#[test]` bodies. **No new peels / fixtures.**
//!
//! Originally split from tests.rs for file-size policy (#102).

#[path = "tests_stack_composite.rs"]
mod composite;
#[path = "tests_stack_depth_a.rs"]
mod depth_a;
#[path = "tests_stack_depth_b.rs"]
mod depth_b;
#[path = "tests_stack_depth_c.rs"]
mod depth_c;
#[path = "tests_stack_depth_d.rs"]
mod depth_d;
