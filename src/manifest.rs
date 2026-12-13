use serde::{Deserialize, Serialize};
use semver::Version;
use std::{collections::BTreeMap, fmt, path::Path};

/// The current launcher's v1 manifest shape. Optional fields remain optional
/// for backward compatibility; unknown fields are rejected.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CliManifest {
    pub schema_version: Option<String>,
    pub package: Package,
    pub cli: Cli,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub kind: Option<String>,
    pub description: String,
    pub license: String,
    pub repository: Repository,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    pub vcs: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cli {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    Parse(String),
    Identity,
    Version,
    Repository,
    Filename,
    Ambiguous,
    Io(String),
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(s) => write!(f, "invalid CLI TOML: {s}"),
            Self::Identity => f.write_str("invalid Atto CLI manifest identity"),
            Self::Version => f.write_str("invalid component SemVer"),
            Self::Repository => f.write_str("expected an AttoLang GitHub repository"),
            Self::Filename => f.write_str("expected a .atto.cli.toml manifest"),
            Self::Ambiguous => f.write_str("ambiguous Atto package manifests"),
            Self::Io(s) => write!(f, "manifest I/O: {s}"),
        }
    }
}
impl std::error::Error for ManifestError {}

pub fn valid_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl CliManifest {
    pub fn parse(input: &str) -> Result<Self, ManifestError> {
        let manifest: Self = toml::from_str(input).map_err(|e| ManifestError::Parse(e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.schema_version.as_deref().is_some_and(|s| s != "1")
            || self.package.kind.as_deref().is_some_and(|s| s != "cli")
            || !valid_name(&self.package.name) || !valid_name(&self.cli.name)
        {
            return Err(ManifestError::Identity);
        }
        Version::parse(&self.package.version).map_err(|_| ManifestError::Version)?;
        // Match the existing projector's ownership-prefix check. This is NOT
        // proof of repository existence, ownership, URL safety or release trust.
        if self.package.repository.vcs != "git"
            || !self.package.repository.url.starts_with("https://github.com/atto-lang/")
        {
            return Err(ManifestError::Repository);
        }
        Ok(())
    }

    /// Read a local, operator-selected manifest. Match existing package-kind
    /// exclusivity; no implicit discovery or execution.
    pub fn read(path: &Path) -> Result<Self, ManifestError> {
        if path.file_name().and_then(|n| n.to_str()) != Some(".atto.cli.toml") {
            return Err(ManifestError::Filename);
        }
        let dir = path.parent().ok_or(ManifestError::Filename)?;
        for name in [".atto.toml", ".atto.pkg.toml"] {
            if dir.join(name).try_exists().map_err(|e| ManifestError::Io(e.to_string()))? {
                return Err(ManifestError::Ambiguous);
            }
        }
        let input = std::fs::read_to_string(path).map_err(|e| ManifestError::Io(e.to_string()))?;
        Self::parse(&input)
    }

    /// Explicit target choice; callers must bind it to their release target.
    /// Projection alone never qualifies or admits an artifact.
    pub fn project_zed(&self, target: ExecutableTarget) -> Result<ZedManifest, ManifestError> {
        self.validate()?;
        let p = &self.package;
        let name = &self.cli.name;
        Ok(ZedManifest {
            package: ZedPackage {
                org: "atto-lang",
                name: p.name.clone(),
                version: p.version.clone(),
                description: p.description.clone(),
                license: p.license.clone(),
                repository: p.repository.clone(),
            },
            bin: BTreeMap::from([(name.clone(), format!("bin/{name}{}", target.suffix()))]),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutableTarget { Unix, Windows }

impl ExecutableTarget {
    pub fn suffix(self) -> &'static str {
        match self { Self::Unix => "", Self::Windows => ".exe" }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ZedManifest {
    pub package: ZedPackage,
    pub bin: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ZedPackage {
    pub org: &'static str,
    pub name: String,
    pub version: String,
    pub description: String,
    pub license: String,
    pub repository: Repository,
}
