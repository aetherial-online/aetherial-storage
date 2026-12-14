# Tutorial 11 — Connecting External S3 SDKs & Tools (AWS SigV4)

Because Ætherial Storage implements standard **AWS Signature V4 (`HMAC-SHA256`)**, existing S3 clients and backup agents connect out of the box.

## 1. Python (`boto3`)

```python
import boto3

s3 = boto3.client(
    "s3",
    endpoint_url="http://127.0.0.1:9000",
    aws_access_key_id="aetherialadmin",
    aws_secret_access_key="aetherialsecret",
    region_name="us-east-1",
)

s3.create_bucket(Bucket="app-uploads")
s3.put_object(Bucket="app-uploads", Key="hello.txt", Body=b"Hello from Python!")
print(s3.get_object(Bucket="app-uploads", Key="hello.txt")["Body"].read())
```

## 2. AWS CLI (`aws s3`)

```bash
export AWS_ACCESS_KEY_ID=aetherialadmin
export AWS_SECRET_ACCESS_KEY=aetherialsecret
export AWS_DEFAULT_REGION=us-east-1

aws --endpoint-url http://127.0.0.1:9000 s3 mb s3://cli-test
aws --endpoint-url http://127.0.0.1:9000 s3 cp ./README.md s3://cli-test/README.md
aws --endpoint-url http://127.0.0.1:9000 s3 ls s3://cli-test/
```

## 3. `rclone` Configuration (`~/.config/rclone/rclone.conf`)

```ini
[aetherial]
type = s3
provider = Other
access_key_id = aetherialadmin
secret_access_key = aetherialsecret
endpoint = http://127.0.0.1:9000
```

Sync any local folder directly to Ætherial Storage:

```bash
rclone sync ./local-backups aetherial:server-backups
```
