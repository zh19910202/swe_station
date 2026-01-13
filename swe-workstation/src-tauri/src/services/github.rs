// GitHub API 服务
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// PR-Issue 关联验证结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrIssueValidation {
    pub is_valid: bool,
    pub pr_number: Option<i64>,
    pub issue_number: Option<i64>,
    pub linked_issues: Vec<LinkedIssue>,
    pub message: String,
}

/// 关联的 Issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkedIssue {
    pub number: i64,
    pub url: String,
}

/// GitHub GraphQL 响应结构
#[derive(Debug, Deserialize)]
struct GraphQLResponse {
    data: Option<GraphQLData>,
    errors: Option<Vec<GraphQLError>>,
}

#[derive(Debug, Deserialize)]
struct GraphQLData {
    repository: Option<RepositoryData>,
}

#[derive(Debug, Deserialize)]
struct RepositoryData {
    #[serde(rename = "pullRequest")]
    pull_request: Option<PullRequestData>,
}

#[derive(Debug, Deserialize)]
struct PullRequestData {
    #[serde(rename = "closingIssuesReferences")]
    closing_issues_references: ClosingIssuesReferences,
}

#[derive(Debug, Deserialize)]
struct ClosingIssuesReferences {
    #[serde(rename = "totalCount")]
    total_count: i64,
    nodes: Vec<IssueNode>,
}

#[derive(Debug, Deserialize)]
struct IssueNode {
    number: i64,
    url: String,
}

#[derive(Debug, Deserialize)]
struct GraphQLError {
    message: String,
}

pub struct GitHubService {
    token: Option<String>,
    client: reqwest::Client,
}

impl GitHubService {
    pub fn new() -> Self {
        Self {
            token: None,
            client: reqwest::Client::new(),
        }
    }

    /// 设置 GitHub Token
    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    /// 从 URL 解析 PR 编号
    fn parse_pr_url(url: &str) -> Option<(String, String, i64)> {
        // 格式: https://github.com/owner/repo/pull/123
        let parts: Vec<&str> = url.trim_end_matches('/').split('/').collect();
        if parts.len() >= 5 && parts.contains(&"pull") {
            let pull_idx = parts.iter().position(|&x| x == "pull")?;
            if pull_idx >= 2 && pull_idx + 1 < parts.len() {
                let owner = parts[pull_idx - 2].to_string();
                let repo = parts[pull_idx - 1].to_string();
                let number = parts[pull_idx + 1].parse::<i64>().ok()?;
                return Some((owner, repo, number));
            }
        }
        None
    }

    /// 从 URL 解析 Issue 编号
    fn parse_issue_url(url: &str) -> Option<i64> {
        // 格式: https://github.com/owner/repo/issues/123
        let parts: Vec<&str> = url.trim_end_matches('/').split('/').collect();
        if parts.len() >= 2 && parts.contains(&"issues") {
            let issue_idx = parts.iter().position(|&x| x == "issues")?;
            if issue_idx + 1 < parts.len() {
                return parts[issue_idx + 1].parse::<i64>().ok();
            }
        }
        None
    }

    /// 验证 PR 和 Issue 的关联性
    pub async fn validate_pr_issue_link(
        &self,
        pr_url: &str,
        issue_url: &str,
    ) -> Result<PrIssueValidation> {
        let token = self.token.as_ref().context("GitHub Token 未设置")?;

        println!("开始验证 PR-Issue 关联:");
        println!("  PR URL: {}", pr_url);
        println!("  Issue URL: {}", issue_url);

        // 解析 PR URL
        let (owner, repo, pr_number) = Self::parse_pr_url(pr_url)
            .context("无法解析 PR URL，格式应为: https://github.com/owner/repo/pull/123")?;

        // 解析 Issue URL
        let issue_number = Self::parse_issue_url(issue_url)
            .context("无法解析 Issue URL，格式应为: https://github.com/owner/repo/issues/123")?;

        println!("解析结果: PR #{} vs Issue #{}", pr_number, issue_number);

        // 构建 GraphQL 查询
        let query = format!(
            r#"
            query {{
              repository(owner: "{}", name: "{}") {{
                pullRequest(number: {}) {{
                  closingIssuesReferences(first: 10) {{
                    totalCount
                    nodes {{
                      number
                      url
                    }}
                  }}
                }}
              }}
            }}
            "#,
            owner, repo, pr_number
        );

        // 发送请求
        let response = self
            .client
            .post("https://api.github.com/graphql")
            .header("Authorization", format!("Bearer {}", token))
            .header("User-Agent", "SWE-Workstation")
            .json(&serde_json::json!({ "query": query }))
            .send()
            .await
            .context("GitHub API 请求失败")?;

        if !response.status().is_success() {
            return Ok(PrIssueValidation {
                is_valid: false,
                pr_number: Some(pr_number),
                issue_number: Some(issue_number),
                linked_issues: vec![],
                message: format!("GitHub API 返回错误: {}", response.status()),
            });
        }

        let result: GraphQLResponse = response.json().await.context("解析 GitHub 响应失败")?;

        // 检查 GraphQL 错误
        if let Some(errors) = result.errors {
            let error_msg = errors
                .iter()
                .map(|e| e.message.clone())
                .collect::<Vec<_>>()
                .join("; ");
            return Ok(PrIssueValidation {
                is_valid: false,
                pr_number: Some(pr_number),
                issue_number: Some(issue_number),
                linked_issues: vec![],
                message: format!("GraphQL 查询错误: {}", error_msg),
            });
        }

        // 提取关联的 Issues
        let linked_issues: Vec<LinkedIssue> = result
            .data
            .and_then(|d| d.repository)
            .and_then(|r| r.pull_request)
            .map(|pr| {
                pr.closing_issues_references
                    .nodes
                    .into_iter()
                    .map(|n| LinkedIssue {
                        number: n.number,
                        url: n.url,
                    })
                    .collect()
            })
            .unwrap_or_default();

        // 检查目标 Issue 是否在关联列表中
        let is_linked = linked_issues.iter().any(|i| i.number == issue_number);
        let linked_issues_count = linked_issues.len();

        println!("关联的 Issues 数量: {}", linked_issues_count);
        for issue in &linked_issues {
            println!("  - Issue #{}", issue.number);
        }
        println!("验证结果: is_linked={}", is_linked);

        // 构建消息
        let message = if is_linked {
            format!(
                "PR #{} 与 Issue #{} 存在关联",
                pr_number, issue_number
            )
        } else if linked_issues_count == 0 {
            format!(
                "PR #{} 没有关联任何 Issue，与 Issue #{} 无关联",
                pr_number, issue_number
            )
        } else {
            let issue_numbers: Vec<i64> = linked_issues.iter().map(|i| i.number).collect();
            format!(
                "PR #{} 关联的 Issues: {:?}，但不包含 Issue #{}",
                pr_number,
                issue_numbers,
                issue_number
            )
        };

        Ok(PrIssueValidation {
            is_valid: is_linked,
            pr_number: Some(pr_number),
            issue_number: Some(issue_number),
            linked_issues,
            message,
        })
    }
}

impl Default for GitHubService {
    fn default() -> Self {
        Self::new()
    }
}
