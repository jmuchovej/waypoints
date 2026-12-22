data "onepassword_item" "service-token-ci" {
  vault = data.onepassword_vault.waypoints.uuid
  uuid  = "kffcq3a5os4b5gjlaeqcubffiq"
}

resource "github_repository_environment" "ci" {
  environment         = "CI"
  repository          = github_repository.waypoints.name
  prevent_self_review = true

  deployment_branch_policy {
    protected_branches     = false
    custom_branch_policies = true
  }
}

resource "github_repository_environment_deployment_policy" "ci-main" {
  repository     = github_repository.waypoints.name
  environment    = github_repository_environment.ci.environment
  branch_pattern = "main"
}

resource "github_repository_environment_deployment_policy" "ci-tags" {
  repository  = github_repository.waypoints.name
  environment = github_repository_environment.ci.environment
  tag_pattern = "v*"
}

resource "github_actions_environment_secret" "ci" {
  repository  = github_repository.waypoints.name
  environment = github_repository_environment.ci.environment
  secret_name = "OP_SERVICE_ACCOUNT_TOKEN"
  value       = data.onepassword_item.service-token-ci.credential
}

resource "github_actions_environment_variable" "ci" {
  repository    = github_repository.waypoints.name
  environment   = github_repository_environment.ci.environment
  variable_name = "SECRETSPEC_PROVIDER"
  value         = "op"
}

data "onepassword_item" "service-token-releases" {
  vault = data.onepassword_vault.waypoints.uuid
  uuid  = "mvqej7rbl2fq5wkx6kmvmh4qqm"
}

resource "github_repository_environment" "releases" {
  environment         = "App Release"
  repository          = github_repository.waypoints.name
  prevent_self_review = true

  deployment_branch_policy {
    protected_branches     = false
    custom_branch_policies = true
  }
}

resource "github_repository_environment_deployment_policy" "releases-tags" {
  repository  = github_repository.waypoints.name
  environment = github_repository_environment.releases.environment
  tag_pattern = "v*"
}

resource "github_actions_environment_secret" "releases" {
  repository  = github_repository.waypoints.name
  environment = github_repository_environment.releases.environment
  secret_name = "OP_SERVICE_ACCOUNT_TOKEN"
  value       = data.onepassword_item.service-token-releases.credential
}

resource "github_actions_environment_variable" "releases" {
  repository    = github_repository.waypoints.name
  environment   = github_repository_environment.releases.environment
  variable_name = "SECRETSPEC_PROVIDER"
  value         = "op"
}

data "onepassword_item" "service-token-website" {
  vault = data.onepassword_vault.waypoints.uuid
  uuid  = "vauvx2sx2gkejoobre7fp7a5h4"
}

resource "github_repository_environment" "website" {
  environment         = "Website"
  repository          = github_repository.waypoints.name
  prevent_self_review = true

  deployment_branch_policy {
    protected_branches     = false
    custom_branch_policies = true
  }
}

resource "github_repository_environment_deployment_policy" "website-main" {
  repository     = github_repository.waypoints.name
  environment    = github_repository_environment.website.environment
  branch_pattern = "main"
}

resource "github_actions_environment_secret" "website" {
  repository  = github_repository.waypoints.name
  environment = github_repository_environment.website.environment
  secret_name = "OP_SERVICE_ACCOUNT_TOKEN"
  value       = data.onepassword_item.service-token-website.credential
}

resource "github_actions_environment_variable" "website" {
  repository    = github_repository.waypoints.name
  environment   = github_repository_environment.website.environment
  variable_name = "SECRETSPEC_PROVIDER"
  value         = "op"
}
