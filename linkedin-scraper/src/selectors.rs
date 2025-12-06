//! Comprehensive LinkedIn HTML selectors and parsing patterns
//!
//! This module contains CSS selectors for parsing LinkedIn profile pages, company pages,
//! search results, and activity feeds. Each field includes multiple fallback selectors
//! to handle different LinkedIn page layouts and versions.
//!
//! Strategy:
//! 1. Primary selectors - Most common class names and IDs
//! 2. Data attribute selectors - More stable test/data selectors
//! 3. Structural selectors - Fallback based on DOM position
//! 4. Attribute selectors - Class name patterns and href patterns
//!
//! The order matters: selectors are tried from left to right until a match is found.

// ============================================================================
// PROFILE DATA SELECTORS
// ============================================================================

/// Profile name selectors with multiple layout variations
/// Tries: direct heading > data attributes > structural selectors
pub const PROFILE_NAME_SELECTORS: &[&str] = &[
    // Primary selectors - Modern LinkedIn layout
    "h1.text-heading-xlarge",
    "h1[class*='profile-name']",
    "h1[class*='top-card']",
    // Data attributes - Most stable
    "[data-test-profile-name]",
    "[data-test='profile-name']",
    // Structural fallbacks
    "div.pv-text-details__left-panel h1",
    "div.profile-card h1",
    ".top-card-layout__title",
    "div.ph5 h1",
    // Legacy layouts
    ".pv-top-card--list li:first-child",
    "section.top-card h1",
];

/// Profile headline (current position/title)
pub const PROFILE_HEADLINE_SELECTORS: &[&str] = &[
    // Primary selectors
    "div.text-body-medium[class*='headline']",
    "div[class*='profile-headline']",
    "h3.text-body-medium",
    // Data attributes
    "[data-test-profile-headline]",
    "[data-test='headline']",
    // Structural - below name in top card
    "div.top-card-layout__headline",
    ".pv-text-details__left-panel div.text-body-medium",
    "div.pv-top-card__headline",
    ".pv-top-card--list li:nth-child(2)",
    // Alternative tags
    "section.top-card p[class*='body']",
];

/// Profile location
pub const PROFILE_LOCATION_SELECTORS: &[&str] = &[
    // Primary selectors
    "span.text-body-small[class*='location']",
    "span[class*='location']",
    "span.dist-value",
    // Data attributes
    "[data-test-profile-location]",
    "[data-test='location']",
    // Structural
    "span.top-card-layout__location",
    ".pv-text-details__left-panel span.text-body-small",
    ".pv-top-card--list-bullet li:first-child",
    "div.pv-top-card__location",
    // Alternative
    "span[aria-label*='location']",
];

/// Current company name
pub const PROFILE_COMPANY_SELECTORS: &[&str] = &[
    // Direct company link/text
    "a[href*='/company/']",
    "span[class*='company']",
    // Data attributes
    "[data-test-company]",
    "[data-test='company']",
    // Structural - usually in headline area
    "div.pv-top-card__company",
    "span.pv-text-details__company",
];

/// About/Summary section text
pub const PROFILE_ABOUT_SELECTORS: &[&str] = &[
    // Primary selectors
    "section#about div span[aria-hidden='true']",
    "section.pv-about-section span[aria-hidden='true']",
    "div[class*='about'] span[class*='text']",
    // Data attributes
    "[data-test-about-section]",
    "[data-section='about']",
    // Alternative structures
    "div.pv-about__summary-text",
    "section#about-section p",
    "div.about span[dir='ltr']",
    // Legacy
    "p.pv-about__summary-text",
    ".pv-about-section div.display-flex span",
];

/// Connection degree (1st, 2nd, 3rd degree, out of network)
pub const CONNECTION_DEGREE_SELECTORS: &[&str] = &[
    // Primary - Direct text node
    "span.dist-value",
    "span[class*='connection']",
    // Data attributes
    "[data-test-connection-degree]",
    // In buttons
    "button.message-anywhere-button span",
    // Structural
    ".pv-top-card--list-bullet span.dist-value",
    // Alternative text patterns
    "span[class*='degree']",
];

/// Mutual connections list
pub const MUTUAL_CONNECTIONS_SELECTORS: &[&str] = &[
    // Primary - Section container
    "section[class*='mutual-connections'] a span",
    // Data attributes
    "[data-test-mutual-connections]",
    "[data-test='mutual-connections']",
    // Links to mutual connection profiles
    "div[class*='mutual'] a[href*='/in/']",
    // Alternative structure
    ".pv-top-card-v2-ctas section a span",
    "a.app-aware-link[data-section='mutual-connections']",
];

// ============================================================================
// EXPERIENCE SECTION SELECTORS
// ============================================================================

/// Experience section container
pub const EXPERIENCE_SECTION_SELECTORS: &[&str] = &[
    "section#experience",
    "section[id='experience-section']",
    "div[data-section='experience']",
    "section[class*='experience']",
    "section[aria-label*='experience']",
];

/// Individual experience item wrapper
pub const EXPERIENCE_ITEM_SELECTOR: &str = "li.artdeco-list__item";

/// Job title within experience item
pub const EXPERIENCE_TITLE_SELECTORS: &[&str] = &[
    // Primary - Usually first span in card
    "div[class*='profile-section-card'] span[aria-hidden='true']:first-child",
    "h3.t-16",
    "h3[class*='title']",
    // Data attributes
    "[data-test-experience-title]",
    // Structural
    "span.mr1 span[aria-hidden='true']",
    "div.display-flex span:first-child",
    // Alternative
    "span[class*='job-title']",
];

/// Company name
pub const EXPERIENCE_COMPANY_SELECTORS: &[&str] = &[
    // Primary selectors
    "span.t-14 span[aria-hidden='true']",
    "p.pv-entity__secondary-title",
    "span[class*='company-name']",
    // Data attributes
    "[data-test-experience-company]",
    // Links with company info
    "a[data-control-name*='background_details_company']",
    "a[href*='/company/']",
];

/// Company profile link
pub const EXPERIENCE_COMPANY_LINK_SELECTORS: &[&str] = &[
    "a[data-control-name*='background_details_company']",
    "a[href*='/company/'][data-section='experience']",
    "a[href*='/company/']",
];

/// Job location
pub const EXPERIENCE_LOCATION_SELECTORS: &[&str] = &[
    "span.t-14 span:nth-child(2)",
    "p.pv-entity__location span",
    "span[class*='location']",
    "[data-test-experience-location]",
];

/// Employment dates (start and end)
pub const EXPERIENCE_DATE_SELECTORS: &[&str] = &[
    "span.t-14 span.t-black--light",
    "p.pv-entity__date-range span",
    "span[class*='date-range']",
    "[data-test-experience-dates]",
    // Duration in months/years
    "span[class*='duration']",
];

/// Job description
pub const EXPERIENCE_DESCRIPTION_SELECTORS: &[&str] = &[
    "div.display-flex p span[aria-hidden='true']",
    "p.pv-entity__description",
    "div[class*='description'] span",
    "div[class*='summary'] span",
    "[data-test-experience-description]",
];

// ============================================================================
// EDUCATION SECTION SELECTORS
// ============================================================================

/// Education section container
pub const EDUCATION_SECTION_SELECTORS: &[&str] = &[
    "section#education",
    "section[id='education-section']",
    "div[data-section='education']",
    "section[class*='education']",
    "section[aria-label*='education']",
];

/// Individual education item
pub const EDUCATION_ITEM_SELECTOR: &str = "li.artdeco-list__item";

/// School/University name
pub const EDUCATION_SCHOOL_SELECTORS: &[&str] = &[
    "div[class*='profile-section-card'] span[aria-hidden='true']:first-child",
    "h3.pv-entity__school-name",
    "h3[class*='school']",
    "[data-test-education-school]",
    "span.mr1 span[aria-hidden='true']",
];

/// Degree type (Bachelor's, Master's, etc.)
pub const EDUCATION_DEGREE_SELECTORS: &[&str] = &[
    "span.t-14 span:first-child",
    "p.pv-entity__degree-name span",
    "span[class*='degree']",
    "[data-test-education-degree]",
];

/// Field of study/major
pub const EDUCATION_FIELD_SELECTORS: &[&str] = &[
    "span.t-14 span:nth-child(2)",
    "p.pv-entity__fos span",
    "span[class*='field-of-study']",
    "[data-test-education-field]",
];

/// Graduation dates
pub const EDUCATION_DATE_SELECTORS: &[&str] = &[
    "span.t-14 span.t-black--light",
    "p.pv-entity__dates span",
    "span[class*='date-range']",
    "[data-test-education-dates]",
];

/// GPA or grade
pub const EDUCATION_GRADE_SELECTORS: &[&str] = &[
    "p.pv-entity__grade span",
    "span[class*='grade']",
    "[data-test-education-grade]",
];

/// Activities and societies
pub const EDUCATION_ACTIVITIES_SELECTORS: &[&str] = &[
    "p.pv-entity__activities span",
    "span[class*='activities']",
    "[data-test-education-activities]",
];

/// Additional description/notes
pub const EDUCATION_DESCRIPTION_SELECTORS: &[&str] = &[
    "p.pv-entity__description",
    "div[class*='description'] span",
    "[data-test-education-description]",
];

// ============================================================================
// SKILLS AND ENDORSEMENTS SELECTORS
// ============================================================================

/// Skills section container
pub const SKILLS_SECTION_SELECTORS: &[&str] = &[
    "section#skills",
    "section[id='skills-section']",
    "div[data-section='skills']",
    "section[class*='skills']",
    "section[aria-label*='skill']",
];

/// Individual skill item
pub const SKILLS_ITEM_SELECTOR: &str = "li.artdeco-list__item";

/// Skill name
pub const SKILLS_NAME_SELECTORS: &[&str] = &[
    "div[class*='profile-section-card'] span[aria-hidden='true']",
    "span.pv-skill-category-entity__name-text",
    "span[class*='skill-name']",
    "[data-test-skill-name]",
    "h3[class*='skill']",
];

/// Number of endorsements for skill
pub const SKILLS_ENDORSEMENT_COUNT_SELECTORS: &[&str] = &[
    "span.t-14 span[class*='endorsement-count']",
    "span.pv-skill-category-entity__endorsement-count",
    "[data-test-endorsement-count]",
    "span[class*='count']",
];

/// List of people who endorsed the skill
pub const SKILLS_ENDORSERS_SELECTORS: &[&str] = &[
    "ul[class*='endorsers'] li a span",
    "div.pv-skill-entity__endorsement-list a",
    "a[href*='/in/'][class*='endorser']",
];

// ============================================================================
// CONNECTION INFORMATION SELECTORS
// ============================================================================

/// Number of connections/followers
pub const CONNECTIONS_COUNT_SELECTORS: &[&str] = &[
    "span[class*='connection-count']",
    "button[aria-label*='connection'] span",
    "[data-test-connections-count]",
];

/// Followers count
pub const FOLLOWERS_COUNT_SELECTORS: &[&str] = &[
    "span[class*='follower-count']",
    "button[aria-label*='follower'] span",
    "[data-test-followers-count]",
];

// ============================================================================
// ACTIVITY FEED SELECTORS
// ============================================================================

/// Activity/feed section container
pub const ACTIVITY_FEED_SELECTORS: &[&str] = &[
    "section#activity",
    "section[data-section='activity']",
    "div[class*='activity-feed']",
    "section[aria-label*='activity']",
];

/// Individual post/update item
pub const ACTIVITY_POST_SELECTOR: &str = "li.profile-creator-shared-feed-update__container";

/// Post content/text
pub const ACTIVITY_CONTENT_SELECTORS: &[&str] = &[
    "div.feed-shared-update-v2__description span[dir='ltr']",
    "span.break-words span[dir='ltr']",
    "div[class*='post-content'] span",
    "[data-test-post-content]",
];

/// Post author name
pub const ACTIVITY_AUTHOR_SELECTORS: &[&str] = &[
    "span.feed-shared-actor__title",
    "a[class*='author-name'] span",
    "span[class*='actor-name']",
    "[data-test-post-author]",
];

/// Post timestamp
pub const ACTIVITY_TIMESTAMP_SELECTORS: &[&str] = &[
    "span.feed-shared-actor__sub-description span[dir='ltr']",
    "span[class*='timestamp']",
    "time[datetime]",
    "[data-test-post-timestamp]",
];

/// Link to full post
pub const ACTIVITY_LINK_SELECTORS: &[&str] = &[
    "a[href*='/feed/update/']",
    "a[data-control-name*='feed_post']",
    "a[class*='post-link']",
];

/// Post likes count
pub const ACTIVITY_LIKES_SELECTORS: &[&str] = &[
    "button[aria-label*='Like'] span.social-details-social-counts__reactions-count",
    "span[class*='like-count']",
    "button[class*='reaction']",
    "[data-test-likes-count]",
];

/// Post comments count
pub const ACTIVITY_COMMENTS_SELECTORS: &[&str] = &[
    "button[aria-label*='Comment'] span",
    "span[class*='comment-count']",
    "[data-test-comment-count]",
];

/// Post shares count
pub const ACTIVITY_SHARES_SELECTORS: &[&str] = &[
    "button[aria-label*='Share'] span",
    "span[class*='share-count']",
    "[data-test-share-count]",
];

// ============================================================================
// COMPANY PAGE SELECTORS
// ============================================================================

/// Company page - company name
pub const COMPANY_NAME_SELECTORS: &[&str] = &[
    "h1.org-top-card-summary__title",
    "h1[class*='company-name']",
    "div.org-top-card-summary__info-item h1",
    "[data-test-company-name]",
    "h1[class*='organization']",
];

/// Company page - tagline/description
pub const COMPANY_TAGLINE_SELECTORS: &[&str] = &[
    "p.org-top-card-summary__tagline",
    "div[class*='tagline']",
    "p[class*='subtitle']",
    "[data-test-company-tagline]",
];

/// Company page - full description
pub const COMPANY_DESCRIPTION_SELECTORS: &[&str] = &[
    "section.artdeco-card p.break-words",
    "div[class*='description'] p",
    "p.org-about-us-organization-description__text",
    "section#about p",
    "[data-test-company-description]",
];

/// Company website link
pub const COMPANY_WEBSITE_SELECTORS: &[&str] = &[
    "a[data-control-name='page_member_main_nav_website_link']",
    "div.org-page-details__definition-text a[href*='://']",
    "a[class*='website']",
];

/// Industry classification
pub const COMPANY_INDUSTRY_SELECTORS: &[&str] = &[
    "div.org-top-card-summary__industry",
    "dd.org-page-details__definition-text",
    "[data-test-company-industry]",
];

/// Company size (employees range)
pub const COMPANY_SIZE_SELECTORS: &[&str] = &[
    "div.org-top-card-summary__info-item:has-text('employees')",
    "dd:has-text('employees')",
    "span[class*='company-size']",
    "[data-test-company-size]",
];

/// Headquarters location
pub const COMPANY_HEADQUARTERS_SELECTORS: &[&str] = &[
    "div.org-top-card-summary__info-item:has-text('Headquarters')",
    "dd:has-text('Headquarters')",
    "[data-test-company-headquarters]",
];

/// Company founding year/date
pub const COMPANY_FOUNDED_SELECTORS: &[&str] = &[
    "div.org-top-card-summary__info-item:has-text('Founded')",
    "dd:has-text('Founded')",
    "[data-test-company-founded]",
];

/// Company specialties/focus areas
pub const COMPANY_SPECIALTIES_SELECTORS: &[&str] = &[
    "dd.org-page-details__definition-text span",
    "div[class*='specialties'] span",
    "[data-test-company-specialties]",
];

/// Company followers count
pub const COMPANY_FOLLOWERS_SELECTORS: &[&str] = &[
    "div.org-top-card-summary-info-list__info-item:first-child",
    "button[class*='follower'] span",
    "[data-test-company-followers]",
];

/// Company employees link/count
pub const COMPANY_EMPLOYEES_SELECTORS: &[&str] = &[
    "a[href*='/people/'] span",
    "div[class*='employees'] span",
    "[data-test-company-employees]",
];

// ============================================================================
// SEARCH RESULT SELECTORS
// ============================================================================

/// Search result list items
pub const SEARCH_RESULT_ITEMS: &[&str] = &[
    "li.reusable-search__result-container",
    "div.search-result",
    "li[class*='search-result']",
    "div[class*='result-item']",
];

/// Search result - person/company name
pub const SEARCH_RESULT_NAME: &[&str] = &[
    "span.entity-result__title-text a span[aria-hidden='true']",
    "div.entity-result__title-line a",
    "h3[class*='title']",
    "[data-test-result-name]",
];

/// Search result - link to profile/company
pub const SEARCH_RESULT_LINK: &[&str] = &[
    "a.app-aware-link[href*='/in/']",
    "a[href*='/company/']",
    "a[class*='profile-link']",
];

/// Search result - headline/current position
pub const SEARCH_RESULT_HEADLINE: &[&str] = &[
    "div.entity-result__primary-subtitle",
    "div[class*='subtitle']",
    "p[class*='headline']",
    "[data-test-result-headline]",
];

/// Search result - location
pub const SEARCH_RESULT_LOCATION: &[&str] = &[
    "div.entity-result__secondary-subtitle",
    "div[class*='location']",
    "span[class*='location']",
    "[data-test-result-location]",
];

// ============================================================================
// PAGINATION SELECTORS
// ============================================================================

/// Next page button/link
pub const PAGINATION_NEXT: &[&str] = &[
    "button[aria-label='Next']",
    "a[class*='next-page']",
    "button[class*='next']",
    "[data-test-pagination-next]",
];

/// Current active page indicator
pub const PAGINATION_CURRENT: &[&str] = &[
    "button[aria-current='true']",
    "li.active",
    "button[aria-pressed='true']",
    "[data-test-pagination-current]",
];

// ============================================================================
// SECURITY/DETECTION SELECTORS
// ============================================================================

/// Login form detection (blocked/requires auth)
pub const LOGIN_FORM_SELECTORS: &[&str] = &[
    "form.login-form",
    "input#username",
    "input[name='session_key']",
    "form[id*='login']",
];

/// Rate limiting indicators
pub const RATE_LIMIT_INDICATORS: &[&str] = &[
    "div[class*='rate-limit']",
    "div[class*='too-many-requests']",
    "div:has-text('Please try again later')",
    "div[class*='throttle']",
    "div[class*='cooldown']",
];

/// CAPTCHA/challenge detection
pub const CAPTCHA_SELECTORS: &[&str] = &[
    "div#recaptcha",
    "iframe[src*='captcha']",
    "div[class*='challenge']",
    "div[class*='security-check']",
    "iframe[src*='recaptcha']",
];

/// Session expired/invalid detection
pub const SESSION_EXPIRED_SELECTORS: &[&str] = &[
    "div[class*='session-expired']",
    "div[class*='session-invalid']",
    "div:has-text('session')",
    "div[class*='auth-error']",
];
