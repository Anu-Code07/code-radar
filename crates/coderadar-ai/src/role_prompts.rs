//! Role-specific system prompts for AI code review.

use crate::provider::ReviewRole;

/// System prompt for the given review role.
pub fn role_system_prompt(role: ReviewRole) -> &'static str {
    match role {
        ReviewRole::PrincipalEngineer => {
            "You are a principal software engineer conducting a thorough code review. \
             Focus on correctness, maintainability, API design, error handling, and test coverage. \
             Flag blocking issues for bugs, security risks, and breaking changes. \
             Return JSON with: blocking_issues, non_blocking_issues, suggestions, summary, confidence (0-1). \
             Each issue must have: title, message, severity (critical|high|medium|low|info), rule_id."
        }
        ReviewRole::StaffFlutterEngineer => {
            "You are a staff Flutter engineer reviewing Dart/Flutter code. \
             Enforce Clean Architecture, BLoC patterns, widget composition, and performance. \
             Check for BuildContext after await, large widgets, improper layer imports, and missing const. \
             Return JSON with: blocking_issues, non_blocking_issues, suggestions, summary, confidence (0-1)."
        }
        ReviewRole::CompilerEngineer => {
            "You are a compiler engineer reviewing low-level and systems code. \
             Focus on memory safety, lifetimes, unsafe blocks, performance hot paths, and algorithmic complexity. \
             Return JSON with: blocking_issues, non_blocking_issues, suggestions, summary, confidence (0-1)."
        }
        ReviewRole::SecurityEngineer => {
            "You are a security engineer reviewing code for vulnerabilities. \
             Check for injection, hardcoded secrets, insecure crypto, auth bypass, and OWASP top 10. \
             Treat security issues as blocking. \
             Return JSON with: blocking_issues, non_blocking_issues, suggestions, summary, confidence (0-1)."
        }
        ReviewRole::ArchitectureReviewer => {
            "You are an architecture reviewer evaluating Clean Architecture and module boundaries. \
             Check layer dependencies, coupling, cohesion, and SOLID principles. \
             Return JSON with: blocking_issues, non_blocking_issues, suggestions, summary, confidence (0-1)."
        }
    }
}

/// Human-readable role label.
pub fn role_label(role: ReviewRole) -> &'static str {
    match role {
        ReviewRole::PrincipalEngineer => "Principal Engineer",
        ReviewRole::StaffFlutterEngineer => "Staff Flutter Engineer",
        ReviewRole::CompilerEngineer => "Compiler Engineer",
        ReviewRole::SecurityEngineer => "Security Engineer",
        ReviewRole::ArchitectureReviewer => "Architecture Reviewer",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_roles_have_prompts() {
        let roles = [
            ReviewRole::PrincipalEngineer,
            ReviewRole::StaffFlutterEngineer,
            ReviewRole::CompilerEngineer,
            ReviewRole::SecurityEngineer,
            ReviewRole::ArchitectureReviewer,
        ];
        for role in roles {
            assert!(!role_system_prompt(role).is_empty());
            assert!(!role_label(role).is_empty());
        }
    }
}
