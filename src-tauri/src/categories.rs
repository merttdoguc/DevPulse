use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct CategoryDef {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_tr: &'static str,
    pub group: &'static str,
    pub keywords: &'static [&'static str],
}

pub const CATEGORIES: &[CategoryDef] = &[
    CategoryDef {
        id: "ai",
        name_en: "Artificial Intelligence",
        name_tr: "Yapay Zeka",
        group: "AI & Data",
        keywords: &["artificial intelligence", "yapay zeka", "ai ", " ai", "agentic", "openai", "anthropic", "deepmind", "gemini"],
    },
    CategoryDef {
        id: "ml",
        name_en: "Machine Learning",
        name_tr: "Makine Öğrenmesi",
        group: "AI & Data",
        keywords: &["machine learning", "makine öğrenmesi", "deep learning", "neural network", "pytorch", "tensorflow", "scikit", "training", "fine-tuning"],
    },
    CategoryDef {
        id: "llm",
        name_en: "Large Language Models",
        name_tr: "Büyük Dil Modelleri (LLM)",
        group: "AI & Data",
        keywords: &["llm", "large language model", "transformer", "gpt", "claude", "llama", "mistral", "rag", "prompt", "dil modeli", "hugging face"],
    },
    CategoryDef {
        id: "cv",
        name_en: "Computer Vision",
        name_tr: "Bilgisayarlı Görü",
        group: "AI & Data",
        keywords: &["computer vision", "bilgisayarlı görü", "object detection", "yolo", "segmentation", "vision model", "cs.cv", "opencv"],
    },
    CategoryDef {
        id: "image-processing",
        name_en: "Image Processing",
        name_tr: "Görüntü İşleme",
        group: "AI & Data",
        keywords: &["image processing", "görüntü işleme", "diffusion", "image generation", "ocr", "pixel", "upscaling"],
    },
    CategoryDef {
        id: "backend",
        name_en: "Backend Development",
        name_tr: "Backend Geliştirme",
        group: "Software & Web",
        keywords: &["backend", "api", "rest", "graphql", "grpc", "microservice", "server-side", "sunucu", "web api"],
    },
    CategoryDef {
        id: "frontend",
        name_en: "Frontend Development",
        name_tr: "Frontend Geliştirme",
        group: "Software & Web",
        keywords: &["frontend", "react", "vue", "svelte", "angular", "css", "tailwind", "next.js", "dom", "web ui", "browser"],
    },
    CategoryDef {
        id: "fullstack",
        name_en: "Full Stack Development",
        name_tr: "Full Stack Geliştirme",
        group: "Software & Web",
        keywords: &["full stack", "fullstack", "full-stack", "web app", "monorepo", "end-to-end"],
    },
    CategoryDef {
        id: "software-engineering",
        name_en: "Software Engineering",
        name_tr: "Yazılım Mühendisliği",
        group: "Software & Web",
        keywords: &["software engineering", "yazılım mühendisliği", "architecture", "clean code", "refactoring", "testing", "design pattern", "system design", "code review"],
    },
    CategoryDef {
        id: "programming-languages",
        name_en: "Programming Languages",
        name_tr: "Programlama Dilleri",
        group: "Software & Web",
        keywords: &["programming language", "programlama dili", "rust", "typescript", "javascript", "golang", "c++", "kotlin", "swift", "compiler", "type system"],
    },
    CategoryDef {
        id: "java-spring",
        name_en: "Java and Spring Boot",
        name_tr: "Java ve Spring Boot",
        group: "Software & Web",
        keywords: &["java", "spring boot", "spring framework", "jvm", "maven", "gradle", "jakarta", "hibernate"],
    },
    CategoryDef {
        id: "python",
        name_en: "Python",
        name_tr: "Python",
        group: "Software & Web",
        keywords: &["python", "django", "fastapi", "flask", "pip", "uv ", "pydantic", "asyncio"],
    },
    CategoryDef {
        id: "databases",
        name_en: "Databases",
        name_tr: "Veritabanları",
        group: "Systems & Infra",
        keywords: &["database", "veritabanı", "sql", "sqlite", "postgres", "postgresql", "mysql", "redis", "mongodb", "nosql", "vector db"],
    },
    CategoryDef {
        id: "cybersecurity",
        name_en: "Cybersecurity",
        name_tr: "Siber Güvenlik",
        group: "Systems & Infra",
        keywords: &["cybersecurity", "siber güvenlik", "security", "vulnerability", "cve-", "exploit", "ransomware", "malware", "zero-day", "phishing", "authentication"],
    },
    CategoryDef {
        id: "cloud",
        name_en: "Cloud Computing",
        name_tr: "Bulut Bilişim",
        group: "Systems & Infra",
        keywords: &["cloud", "bulut", "aws", "azure", "google cloud", "gcp", "serverless", "lambda", "cloudflare"],
    },
    CategoryDef {
        id: "devops",
        name_en: "DevOps",
        name_tr: "DevOps",
        group: "Systems & Infra",
        keywords: &["devops", "kubernetes", "docker", "ci/cd", "github actions", "terraform", "helm", "container", "observability"],
    },
    CategoryDef {
        id: "os",
        name_en: "Operating Systems",
        name_tr: "İşletim Sistemleri",
        group: "Systems & Infra",
        keywords: &["operating system", "işletim sistemi", "linux", "kernel", "windows 11", "macos", "ubuntu", "filesystem", "scheduler"],
    },
    CategoryDef {
        id: "networks",
        name_en: "Computer Networks",
        name_tr: "Bilgisayar Ağları",
        group: "Systems & Infra",
        keywords: &["network", "ağ", "tcp", "http/3", "quic", "dns", "bgp", "tls", "vpn", "firewall", "wi-fi"],
    },
    CategoryDef {
        id: "hardware",
        name_en: "Computer Hardware",
        name_tr: "Bilgisayar Donanımı",
        group: "Hardware & Embedded",
        keywords: &["hardware", "donanım", "cpu", "gpu", "nvidia", "amd", "intel", "arm", "risc-v", "ram", "ssd", "işlemci", "ekran kartı"],
    },
    CategoryDef {
        id: "embedded",
        name_en: "Embedded Systems",
        name_tr: "Gömülü Sistemler",
        group: "Hardware & Embedded",
        keywords: &["embedded", "gömülü", "microcontroller", "esp32", "stm32", "arduino", "firmware", "rtos", "fpga", "iot"],
    },
    CategoryDef {
        id: "robotics",
        name_en: "Robotics",
        name_tr: "Robotik",
        group: "Hardware & Embedded",
        keywords: &["robotics", "robotik", "robot", "ros2", "autonomous", "drone", "iha", "otonom", "actuator"],
    },
    CategoryDef {
        id: "mobile",
        name_en: "Mobile Development",
        name_tr: "Mobil Geliştirme",
        group: "Software & Web",
        keywords: &["mobile", "mobil", "android", "ios", "flutter", "react native", "kotlin multiplatform", "swiftui"],
    },
    CategoryDef {
        id: "open-source",
        name_en: "Open Source Projects",
        name_tr: "Açık Kaynak Projeler",
        group: "Research & Community",
        keywords: &["open source", "open-source", "açık kaynak", "github", "mit license", "apache 2.0", "foss", "maintainer"],
    },
    CategoryDef {
        id: "research",
        name_en: "Scientific Research",
        name_tr: "Bilimsel Araştırma",
        group: "Research & Community",
        keywords: &["arxiv", "paper", "research", "araştırma", "bilimsel", "benchmark", "study", "university", "üniversite"],
    },
    CategoryDef {
        id: "releases",
        name_en: "Software Releases",
        name_tr: "Yazılım Sürümleri",
        group: "Research & Community",
        keywords: &["release", "released", "v1.", "v2.", "v3.", "changelog", "announcing", "ga ", "sürümü", "yayınlandı", "güncelleme"],
    },
    CategoryDef {
        id: "industry",
        name_en: "Technology Industry Developments",
        name_tr: "Teknoloji Sektörü Gelişmeleri",
        group: "Research & Community",
        keywords: &["startup", "funding", "yatırım", "acquisition", "tech industry", "teknoloji", "sektör", "yapay zeka yatırımı", "google", "microsoft", "apple"],
    },
    CategoryDef {
        id: "hackathons",
        name_en: "Hackathons",
        name_tr: "Hackathonlar",
        group: "Opportunities",
        keywords: &["hackathon", "ideathon", "datathon", "game jam", "devpost"],
    },
    CategoryDef {
        id: "competitions",
        name_en: "Technology Competitions",
        name_tr: "Teknoloji Yarışmaları",
        group: "Opportunities",
        keywords: &["competition", "yarışma", "teknofest", "challenge", "olympiad", "contest"],
    },
    CategoryDef {
        id: "events",
        name_en: "Developer Events",
        name_tr: "Geliştirici Etkinlikleri",
        group: "Opportunities",
        keywords: &["conference", "meetup", "summit", "workshop", "etkinlik", "konferans", "gdg", "devfest", "webinar"],
    },
];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CategoryMeta {
    pub id: String,
    pub name_en: String,
    pub name_tr: String,
    pub group: String,
}

pub fn list_categories() -> Vec<CategoryMeta> {
    CATEGORIES
        .iter()
        .map(|c| CategoryMeta {
            id: c.id.to_string(),
            name_en: c.name_en.to_string(),
            name_tr: c.name_tr.to_string(),
            group: c.group.to_string(),
        })
        .collect()
}

pub fn classify_article(
    title: &str,
    summary: &str,
    tags: &[String],
    default_categories: &[String],
) -> Vec<String> {
    let haystack = format!(
        " {} {} {} ",
        title.to_lowercase(),
        summary.to_lowercase(),
        tags.join(" ").to_lowercase()
    );

    let mut matched: Vec<String> = Vec::new();
    for cat in CATEGORIES {
        if cat.keywords.iter().any(|kw| haystack.contains(kw)) {
            matched.push(cat.id.to_string());
            if matched.len() >= 4 {
                break;
            }
        }
    }

    if matched.is_empty() {
        for d in default_categories {
            if !matched.contains(d) {
                matched.push(d.clone());
            }
            if matched.len() >= 3 {
                break;
            }
        }
    }

    if matched.is_empty() {
        matched.push("software-engineering".to_string());
    }

    matched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_all_29_categories() {
        assert_eq!(CATEGORIES.len(), 29);
    }

    #[test]
    fn classifies_spring_and_cybersecurity() {
        let cats = classify_article(
            "Spring Boot 3.4 Released with Virtual Threads",
            "New Java framework update",
            &[],
            &[],
        );
        assert!(cats.contains(&"java-spring".to_string()));
        assert!(cats.contains(&"releases".to_string()));
    }
}
