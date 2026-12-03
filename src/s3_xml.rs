#[derive(Debug, Clone)]
pub struct ObjectEntryMeta {
    pub key: String,
    pub size: u64,
    pub last_modified_iso: String,
    pub etag: String,
}

pub fn xml_list_buckets(buckets: &[String]) -> String {
    let mut items = String::new();
    for b in buckets {
        items.push_str(&format!(
            "<Bucket><Name>{b}</Name><CreationDate>2026-01-01T00:00:00.000Z</CreationDate></Bucket>"
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ListAllMyBucketsResult xmlns="http://amazonaws.com">
  <Owner><ID>aetherial</ID><DisplayName>aetherial</DisplayName></Owner>
  <Buckets>{items}</Buckets>
</ListAllMyBucketsResult>"#
    )
}

pub fn xml_list_objects_v2(bucket: &str, prefix: &str, objects: &[ObjectEntryMeta]) -> String {
    let mut contents = String::new();
    for obj in objects {
        contents.push_str(&format!(
            "<Contents><Key>{}</Key><LastModified>{}</LastModified><ETag>&quot;{}&quot;</ETag><Size>{}</Size><StorageClass>STANDARD</StorageClass></Contents>",
            obj.key, obj.last_modified_iso, obj.etag, obj.size
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://amazonaws.com">
  <Name>{bucket}</Name>
  <Prefix>{prefix}</Prefix>
  <KeyCount>{}</KeyCount>
  <MaxKeys>1000</MaxKeys>
  <IsTruncated>false</IsTruncated>
  {contents}
</ListBucketResult>"#,
        objects.len()
    )
}

pub fn xml_error(code: &str, message: &str, resource: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Error>
  <Code>{code}</Code>
  <Message>{message}</Message>
  <Resource>{resource}</Resource>
</Error>"#
    )
}
