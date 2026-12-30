use std::collections::BTreeMap;
use std::fmt;

use crate::xml::{parse_xml, XmlElement};

pub type Tags = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq)]
pub struct SurveyPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContourLine {
    pub id: String,
    pub elevation_m: f64,
    pub points: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PitNode {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub tags: Tags,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MineSegment {
    pub id: String,
    pub node_refs: Vec<String>,
    pub tags: Tags,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MineDocument {
    pub name: String,
    pub grid_cell_m: f64,
    pub survey_points: Vec<SurveyPoint>,
    pub contours: Vec<ContourLine>,
    pub nodes: BTreeMap<String, PitNode>,
    pub segments: Vec<MineSegment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinePlanError {
    pub message: String,
}

impl fmt::Display for MinePlanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "mine plan parse error: {}", self.message)
    }
}

impl std::error::Error for MinePlanError {}

pub fn parse_mine_plan(xml_text: &str) -> Result<MineDocument, MinePlanError> {
    let root = parse_xml(xml_text).map_err(|err| MinePlanError {
        message: err.to_string(),
    })?;
    if root.tag != "mine" {
        return Err(MinePlanError {
            message: format!("expected <mine> root element, found <{}>", root.tag),
        });
    }

    let name = root
        .attrs
        .get("name")
        .cloned()
        .unwrap_or_else(|| "open-pit".to_string());
    let grid_cell_m = root
        .attrs
        .get("grid_cell_m")
        .map(|val| parse_f64(val, "grid_cell_m"))
        .transpose()?
        .unwrap_or(100.0);
    if !grid_cell_m.is_finite() || grid_cell_m <= 0.0 {
        return Err(MinePlanError {
            message: "grid_cell_m must be a positive finite number".to_string(),
        });
    }

    let mut survey_points = Vec::new();
    let mut contours = Vec::new();
    let mut nodes = BTreeMap::new();
    let mut segments = Vec::new();

    for child in &root.children {
        match child.tag.as_str() {
            "dem" => parse_dem(child, &mut survey_points, &mut contours)?,
            "node" => {
                let node = parse_node(child)?;
                nodes.insert(node.id.clone(), node);
            }
            "segment" => segments.push(parse_segment(child)?),
            _ => {}
        }
    }

    Ok(MineDocument {
        name,
        grid_cell_m,
        survey_points,
        contours,
        nodes,
        segments,
    })
}

fn parse_dem(
    element: &XmlElement,
    survey_points: &mut Vec<SurveyPoint>,
    contours: &mut Vec<ContourLine>,
) -> Result<(), MinePlanError> {
    for child in &element.children {
        match child.tag.as_str() {
            "point" => {
                let x_coord = required_f64(child, "x")?;
                let y_coord = required_f64(child, "y")?;
                let z_coord = required_f64(child, "z")?;
                survey_points.push(SurveyPoint {
                    x: x_coord,
                    y: y_coord,
                    z: z_coord,
                });
            }
            "contour" => {
                let id = required_attr(child, "id")?.to_string();
                let elevation_m = required_f64(child, "elevation_m")?;
                let mut points = Vec::new();
                for vertex in &child.children {
                    if vertex.tag == "pt" {
                        let x_coord = required_f64(vertex, "x")?;
                        let y_coord = required_f64(vertex, "y")?;
                        points.push([x_coord, y_coord]);
                    }
                }
                contours.push(ContourLine {
                    id,
                    elevation_m,
                    points,
                });
            }
            _ => {}
        }
    }
    Ok(())
}

fn parse_node(element: &XmlElement) -> Result<PitNode, MinePlanError> {
    let id = required_attr(element, "id")?.to_string();
    let x_coord = required_f64(element, "x")?;
    let y_coord = required_f64(element, "y")?;
    let z_coord = required_f64(element, "z")?;
    let tags = collect_tags(element);
    Ok(PitNode {
        id,
        x: x_coord,
        y: y_coord,
        z: z_coord,
        tags,
    })
}

fn parse_segment(element: &XmlElement) -> Result<MineSegment, MinePlanError> {
    let id = required_attr(element, "id")?.to_string();
    let mut node_refs = Vec::new();
    let mut tags = collect_tags(element);

    if let Some(kind) = element.attrs.get("kind") {
        tags.entry("kind".to_string())
            .or_insert_with(|| kind.clone());
    }
    if let Some(name) = element.attrs.get("name") {
        tags.entry("name".to_string())
            .or_insert_with(|| name.clone());
    }

    for child in &element.children {
        if child.tag == "nd" {
            let reference = required_attr(child, "ref")?.to_string();
            node_refs.push(reference);
        }
    }

    Ok(MineSegment {
        id,
        node_refs,
        tags,
    })
}

fn collect_tags(element: &XmlElement) -> Tags {
    let mut tags = BTreeMap::new();
    for child in &element.children {
        if child.tag == "tag" {
            if let (Some(key), Some(val)) = (child.attrs.get("k"), child.attrs.get("v")) {
                tags.insert(key.clone(), val.clone());
            }
        }
    }
    tags
}

fn required_attr<'a>(element: &'a XmlElement, name: &str) -> Result<&'a str, MinePlanError> {
    element
        .attrs
        .get(name)
        .map(String::as_str)
        .ok_or_else(|| MinePlanError {
            message: format!("<{}> missing required attribute '{name}'", element.tag),
        })
}

fn required_f64(element: &XmlElement, name: &str) -> Result<f64, MinePlanError> {
    let raw = required_attr(element, name)?;
    parse_f64(raw, name)
}

fn parse_f64(raw: &str, name: &str) -> Result<f64, MinePlanError> {
    let parsed = raw.parse::<f64>().map_err(|_| MinePlanError {
        message: format!("invalid number '{raw}' for attribute '{name}'"),
    })?;
    if !parsed.is_finite() {
        return Err(MinePlanError {
            message: format!("non-finite number '{raw}' for attribute '{name}'"),
        });
    }
    Ok(parsed)
}
