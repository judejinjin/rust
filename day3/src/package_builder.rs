#[derive(Debug)]
pub enum Language {
    Rust,
    Java,
    Perl,
}

#[derive(Clone, Debug)]
pub struct Dependency {
    pub name: String,
    pub version_expression: String,
}

/// A representation of a software package.
#[derive(Debug)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub dependencies: Vec<Dependency>,
    pub language: Option<Language>,
}

impl Package {
    /// Return a representation of this package as a dependency, for use in
    /// building other packages.
    pub fn as_dependency(&self) -> Dependency {
        Dependency {
            name: self.name.clone(),
            version_expression: format!("^{}", self.version),
        }
    }
}

/// A builder for a Package. Use `build()` to create the `Package` itself.
pub struct PackageBuilder(Package);

impl PackageBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        PackageBuilder(Package {
            name: name.into(),
            version: String::new(),
            authors: Vec::new(),
            dependencies: Vec::new(),
            language: None,
        })
    }

    /// Set the package version.
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.0.version = version.into();
        // why self.0 and not just self?
        // Because self is a PackageBuilder, which is a tuple struct containing a Package.
        // why is it a tuple struct and not a regular struct?
        // Because it's a common pattern in Rust to use tuple structs for simple wrappers.
        // how to access the fields of a tuple struct?
        // By using .0, .1, etc. to access the fields by their index
        // how to use a regular struct for wrappers?
        // By defining a struct with named fields and implementing methods on it.
        // give an example of a regular struct wrapper
        // struct Wrapper {
        //     value: T,
        // }
        // impl Wrapper {
        //     fn new(value: T) -> Self {
        //         Wrapper { value }
        //     }
        //     fn get(&self) -> &T {
        //         &self.value
        //     }
        // }
        self
    }

    /// Set the package authors.
    pub fn authors(mut self, authors: Vec<String>) -> Self {
        self.0.authors = authors;
        self
    }

    /// Add an additional dependency.
    pub fn dependency(mut self, dependency: Dependency) -> Self {
        self.0.dependencies.push(dependency);
        self
    }

    /// Set the language. If not set, language defaults to None.
    pub fn language(mut self, language: Language) -> Self {
        self.0.language = Some(language);
        self
    }

    pub fn build(self) -> Package {
        self.0
    }
}
