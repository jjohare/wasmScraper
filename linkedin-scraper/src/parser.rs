use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::selectors::*;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("Failed to parse selector: {0}")]
    SelectorError(String),
    #[error("Required field not found: {0}")]
    MissingField(String),
    #[error("Invalid HTML structure")]
    InvalidStructure,
    #[error("Data extraction failed: {0}")]
    ExtractionError(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkedInProfile {
    pub name: String,
    pub headline: Option<String>,
    pub location: Option<String>,
    pub about: Option<String>,
    pub current_company: Option<String>,
    pub current_position: Option<String>,
    pub connection_degree: ConnectionDegree,
    pub mutual_connections: Vec<String>,
    pub experience: Vec<Experience>,
    pub education: Vec<Education>,
    pub skills: Vec<Skill>,
    pub profile_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConnectionDegree {
    First,
    Second,
    Third,
    OutOfNetwork,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experience {
    pub title: String,
    pub company: String,
    pub company_url: Option<String>,
    pub location: Option<String>,
    pub start_date: String,
    pub end_date: Option<String>,
    pub description: Option<String>,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education {
    pub school: String,
    pub degree: Option<String>,
    pub field_of_study: Option<String>,
    pub start_year: Option<String>,
    pub end_year: Option<String>,
    pub grade: Option<String>,
    pub activities: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub endorsements: u32,
    pub endorsers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityPost {
    pub content: String,
    pub author: String,
    pub timestamp: String,
    pub likes: u32,
    pub comments: u32,
    pub shares: u32,
    pub post_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyPage {
    pub name: String,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub website: Option<String>,
    pub industry: Option<String>,
    pub company_size: Option<String>,
    pub headquarters: Option<String>,
    pub founded: Option<String>,
    pub specialties: Vec<String>,
    pub follower_count: u32,
    pub employee_count: Option<String>,
}

pub struct LinkedInParser {
    fallback_enabled: bool,
}

impl LinkedInParser {
    pub fn new() -> Self {
        Self {
            fallback_enabled: true,
        }
    }

    pub fn with_fallback(mut self, enabled: bool) -> Self {
        self.fallback_enabled = enabled;
        self
    }

    /// Parse a LinkedIn profile page
    pub fn parse_profile(&self, html: &str, url: String) -> Result<LinkedInProfile, ParserError> {
        let document = Html::parse_document(html);

        let name = self.extract_name(&document)?;
        let headline = self.extract_headline(&document);
        let location = self.extract_location(&document);
        let about = self.extract_about(&document);
        let (current_position, current_company) = self.extract_current_position(&document);
        let connection_degree = self.extract_connection_degree(&document);
        let mutual_connections = self.extract_mutual_connections(&document);
        let experience = self.extract_experience(&document);
        let education = self.extract_education(&document);
        let skills = self.extract_skills(&document);

        Ok(LinkedInProfile {
            name,
            headline,
            location,
            about,
            current_company,
            current_position,
            connection_degree,
            mutual_connections,
            experience,
            education,
            skills,
            profile_url: url,
        })
    }

    /// Extract profile name with fallback selectors
    fn extract_name(&self, document: &Html) -> Result<String, ParserError> {
        for selector_str in PROFILE_NAME_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    let name = element.text().collect::<String>().trim().to_string();
                    if !name.is_empty() {
                        return Ok(name);
                    }
                }
            }
        }
        Err(ParserError::MissingField("name".to_string()))
    }

    /// Extract headline/title
    fn extract_headline(&self, document: &Html) -> Option<String> {
        for selector_str in PROFILE_HEADLINE_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    let headline = element.text().collect::<String>().trim().to_string();
                    if !headline.is_empty() {
                        return Some(headline);
                    }
                }
            }
        }
        None
    }

    /// Extract location
    fn extract_location(&self, document: &Html) -> Option<String> {
        for selector_str in PROFILE_LOCATION_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    let location = element.text().collect::<String>().trim().to_string();
                    if !location.is_empty() {
                        return Some(location);
                    }
                }
            }
        }
        None
    }

    /// Extract about section
    fn extract_about(&self, document: &Html) -> Option<String> {
        for selector_str in PROFILE_ABOUT_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    let about = element.text().collect::<String>().trim().to_string();
                    if !about.is_empty() {
                        return Some(about);
                    }
                }
            }
        }
        None
    }

    /// Extract current position and company
    fn extract_current_position(&self, document: &Html) -> (Option<String>, Option<String>) {
        let mut position = None;
        let mut company = None;

        for selector_str in EXPERIENCE_SECTION_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(exp_section) = document.select(&selector).next() {
                    // Try to find the first (current) experience
                    if let Ok(item_selector) = Selector::parse(EXPERIENCE_ITEM_SELECTOR) {
                        if let Some(first_exp) = exp_section.select(&item_selector).next() {
                            position = self.extract_text_from_element(&first_exp, EXPERIENCE_TITLE_SELECTORS);
                            company = self.extract_text_from_element(&first_exp, EXPERIENCE_COMPANY_SELECTORS);
                            break;
                        }
                    }
                }
            }
        }

        (position, company)
    }

    /// Extract connection degree
    fn extract_connection_degree(&self, document: &Html) -> ConnectionDegree {
        for selector_str in CONNECTION_DEGREE_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    let text = element.text().collect::<String>().to_lowercase();

                    if text.contains("1st") {
                        return ConnectionDegree::First;
                    } else if text.contains("2nd") {
                        return ConnectionDegree::Second;
                    } else if text.contains("3rd") {
                        return ConnectionDegree::Third;
                    }
                }
            }
        }
        ConnectionDegree::OutOfNetwork
    }

    /// Extract mutual connections
    fn extract_mutual_connections(&self, document: &Html) -> Vec<String> {
        let mut connections = Vec::new();

        for selector_str in MUTUAL_CONNECTIONS_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    let name = element.text().collect::<String>().trim().to_string();
                    if !name.is_empty() && !connections.contains(&name) {
                        connections.push(name);
                    }
                }
                if !connections.is_empty() {
                    break;
                }
            }
        }

        connections
    }

    /// Extract work experience
    fn extract_experience(&self, document: &Html) -> Vec<Experience> {
        let mut experiences = Vec::new();

        for section_selector_str in EXPERIENCE_SECTION_SELECTORS {
            if let Ok(section_selector) = Selector::parse(section_selector_str) {
                if let Some(exp_section) = document.select(&section_selector).next() {
                    if let Ok(item_selector) = Selector::parse(EXPERIENCE_ITEM_SELECTOR) {
                        for item in exp_section.select(&item_selector) {
                            if let Some(exp) = self.parse_experience_item(&item) {
                                experiences.push(exp);
                            }
                        }
                    }
                    break;
                }
            }
        }

        experiences
    }

    /// Parse individual experience item
    fn parse_experience_item(&self, element: &scraper::ElementRef) -> Option<Experience> {
        let title = self.extract_text_from_element(element, EXPERIENCE_TITLE_SELECTORS)?;
        let company = self.extract_text_from_element(element, EXPERIENCE_COMPANY_SELECTORS)?;

        let company_url = self.extract_href_from_element(element, EXPERIENCE_COMPANY_LINK_SELECTORS);
        let location = self.extract_text_from_element(element, EXPERIENCE_LOCATION_SELECTORS);
        let date_range = self.extract_text_from_element(element, EXPERIENCE_DATE_SELECTORS);
        let description = self.extract_text_from_element(element, EXPERIENCE_DESCRIPTION_SELECTORS);

        let (start_date, end_date, is_current) = self.parse_date_range(date_range.as_deref());

        Some(Experience {
            title,
            company,
            company_url,
            location,
            start_date,
            end_date,
            description,
            is_current,
        })
    }

    /// Extract education history
    fn extract_education(&self, document: &Html) -> Vec<Education> {
        let mut education = Vec::new();

        for section_selector_str in EDUCATION_SECTION_SELECTORS {
            if let Ok(section_selector) = Selector::parse(section_selector_str) {
                if let Some(edu_section) = document.select(&section_selector).next() {
                    if let Ok(item_selector) = Selector::parse(EDUCATION_ITEM_SELECTOR) {
                        for item in edu_section.select(&item_selector) {
                            if let Some(edu) = self.parse_education_item(&item) {
                                education.push(edu);
                            }
                        }
                    }
                    break;
                }
            }
        }

        education
    }

    /// Parse individual education item
    fn parse_education_item(&self, element: &scraper::ElementRef) -> Option<Education> {
        let school = self.extract_text_from_element(element, EDUCATION_SCHOOL_SELECTORS)?;

        let degree = self.extract_text_from_element(element, EDUCATION_DEGREE_SELECTORS);
        let field_of_study = self.extract_text_from_element(element, EDUCATION_FIELD_SELECTORS);
        let date_range = self.extract_text_from_element(element, EDUCATION_DATE_SELECTORS);
        let grade = self.extract_text_from_element(element, EDUCATION_GRADE_SELECTORS);
        let activities = self.extract_text_from_element(element, EDUCATION_ACTIVITIES_SELECTORS);
        let description = self.extract_text_from_element(element, EDUCATION_DESCRIPTION_SELECTORS);

        let (start_year, end_year) = self.parse_education_dates(date_range.as_deref());

        Some(Education {
            school,
            degree,
            field_of_study,
            start_year,
            end_year,
            grade,
            activities,
            description,
        })
    }

    /// Extract skills and endorsements
    fn extract_skills(&self, document: &Html) -> Vec<Skill> {
        let mut skills = Vec::new();

        for section_selector_str in SKILLS_SECTION_SELECTORS {
            if let Ok(section_selector) = Selector::parse(section_selector_str) {
                if let Some(skills_section) = document.select(&section_selector).next() {
                    if let Ok(item_selector) = Selector::parse(SKILLS_ITEM_SELECTOR) {
                        for item in skills_section.select(&item_selector) {
                            if let Some(skill) = self.parse_skill_item(&item) {
                                skills.push(skill);
                            }
                        }
                    }
                    break;
                }
            }
        }

        skills
    }

    /// Parse individual skill item
    fn parse_skill_item(&self, element: &scraper::ElementRef) -> Option<Skill> {
        let name = self.extract_text_from_element(element, SKILLS_NAME_SELECTORS)?;

        let endorsement_count = self.extract_text_from_element(element, SKILLS_ENDORSEMENT_COUNT_SELECTORS)
            .and_then(|s| self.parse_number(&s))
            .unwrap_or(0);

        let endorsers = self.extract_endorsers(element);

        Some(Skill {
            name,
            endorsements: endorsement_count,
            endorsers,
        })
    }

    /// Extract endorsers for a skill
    fn extract_endorsers(&self, element: &scraper::ElementRef) -> Vec<String> {
        let mut endorsers = Vec::new();

        for selector_str in SKILLS_ENDORSERS_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                for endorser_element in element.select(&selector) {
                    let name = endorser_element.text().collect::<String>().trim().to_string();
                    if !name.is_empty() && !endorsers.contains(&name) {
                        endorsers.push(name);
                    }
                }
                if !endorsers.is_empty() {
                    break;
                }
            }
        }

        endorsers
    }

    /// Parse activity feed
    pub fn parse_activity(&self, html: &str) -> Result<Vec<ActivityPost>, ParserError> {
        let document = Html::parse_document(html);
        let mut posts = Vec::new();

        for section_selector_str in ACTIVITY_FEED_SELECTORS {
            if let Ok(section_selector) = Selector::parse(section_selector_str) {
                if let Some(feed_section) = document.select(&section_selector).next() {
                    if let Ok(item_selector) = Selector::parse(ACTIVITY_POST_SELECTOR) {
                        for item in feed_section.select(&item_selector) {
                            if let Some(post) = self.parse_activity_post(&item) {
                                posts.push(post);
                            }
                        }
                    }
                    break;
                }
            }
        }

        Ok(posts)
    }

    /// Parse individual activity post
    fn parse_activity_post(&self, element: &scraper::ElementRef) -> Option<ActivityPost> {
        let content = self.extract_text_from_element(element, ACTIVITY_CONTENT_SELECTORS)?;
        let author = self.extract_text_from_element(element, ACTIVITY_AUTHOR_SELECTORS)?;
        let timestamp = self.extract_text_from_element(element, ACTIVITY_TIMESTAMP_SELECTORS)?;
        let post_url = self.extract_href_from_element(element, ACTIVITY_LINK_SELECTORS)?;

        let likes = self.extract_text_from_element(element, ACTIVITY_LIKES_SELECTORS)
            .and_then(|s| self.parse_number(&s))
            .unwrap_or(0);

        let comments = self.extract_text_from_element(element, ACTIVITY_COMMENTS_SELECTORS)
            .and_then(|s| self.parse_number(&s))
            .unwrap_or(0);

        let shares = self.extract_text_from_element(element, ACTIVITY_SHARES_SELECTORS)
            .and_then(|s| self.parse_number(&s))
            .unwrap_or(0);

        Some(ActivityPost {
            content,
            author,
            timestamp,
            likes,
            comments,
            shares,
            post_url,
        })
    }

    /// Parse company page
    pub fn parse_company(&self, html: &str) -> Result<CompanyPage, ParserError> {
        let document = Html::parse_document(html);

        let name = self.extract_company_name(&document)?;
        let tagline = self.extract_text_with_selectors(&document, COMPANY_TAGLINE_SELECTORS);
        let description = self.extract_text_with_selectors(&document, COMPANY_DESCRIPTION_SELECTORS);
        let website = self.extract_text_with_selectors(&document, COMPANY_WEBSITE_SELECTORS);
        let industry = self.extract_text_with_selectors(&document, COMPANY_INDUSTRY_SELECTORS);
        let company_size = self.extract_text_with_selectors(&document, COMPANY_SIZE_SELECTORS);
        let headquarters = self.extract_text_with_selectors(&document, COMPANY_HEADQUARTERS_SELECTORS);
        let founded = self.extract_text_with_selectors(&document, COMPANY_FOUNDED_SELECTORS);
        let specialties = self.extract_specialties(&document);

        let follower_count = self.extract_text_with_selectors(&document, COMPANY_FOLLOWERS_SELECTORS)
            .and_then(|s| self.parse_number(&s))
            .unwrap_or(0);

        let employee_count = self.extract_text_with_selectors(&document, COMPANY_EMPLOYEES_SELECTORS);

        Ok(CompanyPage {
            name,
            tagline,
            description,
            website,
            industry,
            company_size,
            headquarters,
            founded,
            specialties,
            follower_count,
            employee_count,
        })
    }

    /// Extract company name
    fn extract_company_name(&self, document: &Html) -> Result<String, ParserError> {
        for selector_str in COMPANY_NAME_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    let name = element.text().collect::<String>().trim().to_string();
                    if !name.is_empty() {
                        return Ok(name);
                    }
                }
            }
        }
        Err(ParserError::MissingField("company name".to_string()))
    }

    /// Extract company specialties
    fn extract_specialties(&self, document: &Html) -> Vec<String> {
        let mut specialties = Vec::new();

        for selector_str in COMPANY_SPECIALTIES_SELECTORS {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    let specialty = element.text().collect::<String>().trim().to_string();
                    if !specialty.is_empty() && !specialties.contains(&specialty) {
                        specialties.push(specialty);
                    }
                }
                if !specialties.is_empty() {
                    break;
                }
            }
        }

        specialties
    }

    // Helper methods

    fn extract_text_from_element(&self, element: &scraper::ElementRef, selectors: &[&str]) -> Option<String> {
        for selector_str in selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(el) = element.select(&selector).next() {
                    let text = el.text().collect::<String>().trim().to_string();
                    if !text.is_empty() {
                        return Some(text);
                    }
                }
            }
        }
        None
    }

    fn extract_href_from_element(&self, element: &scraper::ElementRef, selectors: &[&str]) -> Option<String> {
        for selector_str in selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(el) = element.select(&selector).next() {
                    if let Some(href) = el.value().attr("href") {
                        return Some(href.to_string());
                    }
                }
            }
        }
        None
    }

    fn extract_text_with_selectors(&self, document: &Html, selectors: &[&str]) -> Option<String> {
        for selector_str in selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    let text = element.text().collect::<String>().trim().to_string();
                    if !text.is_empty() {
                        return Some(text);
                    }
                }
            }
        }
        None
    }

    fn parse_date_range(&self, date_str: Option<&str>) -> (String, Option<String>, bool) {
        if let Some(dates) = date_str {
            let parts: Vec<&str> = dates.split('-').map(|s| s.trim()).collect();

            if parts.len() == 2 {
                let start = parts[0].to_string();
                let end = parts[1].to_string();
                let is_current = end.to_lowercase().contains("present") || end.to_lowercase().contains("current");

                return (start, if is_current { None } else { Some(end) }, is_current);
            } else if parts.len() == 1 {
                return (parts[0].to_string(), None, true);
            }
        }

        ("Unknown".to_string(), None, false)
    }

    fn parse_education_dates(&self, date_str: Option<&str>) -> (Option<String>, Option<String>) {
        if let Some(dates) = date_str {
            let parts: Vec<&str> = dates.split('-').map(|s| s.trim()).collect();

            if parts.len() == 2 {
                return (Some(parts[0].to_string()), Some(parts[1].to_string()));
            } else if parts.len() == 1 {
                return (Some(parts[0].to_string()), None);
            }
        }

        (None, None)
    }

    fn parse_number(&self, text: &str) -> Option<u32> {
        // Remove common formatting: commas, "K", "M", etc.
        let cleaned = text.replace(",", "").replace(" ", "");

        if let Some(k_pos) = cleaned.to_lowercase().find('k') {
            if let Ok(num) = cleaned[..k_pos].parse::<f32>() {
                return Some((num * 1000.0) as u32);
            }
        } else if let Some(m_pos) = cleaned.to_lowercase().find('m') {
            if let Ok(num) = cleaned[..m_pos].parse::<f32>() {
                return Some((num * 1000000.0) as u32);
            }
        }

        // Try direct parsing
        cleaned.chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u32>()
            .ok()
    }
}

impl Default for LinkedInParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_number() {
        let parser = LinkedInParser::new();

        assert_eq!(parser.parse_number("1,234"), Some(1234));
        assert_eq!(parser.parse_number("5.2K"), Some(5200));
        assert_eq!(parser.parse_number("1.5M"), Some(1500000));
        assert_eq!(parser.parse_number("42"), Some(42));
    }

    #[test]
    fn test_parse_date_range() {
        let parser = LinkedInParser::new();

        let (start, end, is_current) = parser.parse_date_range(Some("Jan 2020 - Present"));
        assert_eq!(start, "Jan 2020");
        assert_eq!(end, None);
        assert_eq!(is_current, true);

        let (start, end, is_current) = parser.parse_date_range(Some("Jan 2018 - Dec 2019"));
        assert_eq!(start, "Jan 2018");
        assert_eq!(end, Some("Dec 2019".to_string()));
        assert_eq!(is_current, false);
    }
}
