## 2024-05-24 - Rate Limiting Added to Sentinel Endpoint

**Vulnerability:** Found `get_context` and `report_action` endpoints did not have rate limiting enforcement, potentially allowing DoS attacks or excessive credential enumeration. Also found overly permissive CORS rules.
**Learning:** Adding rate limiting to the endpoints ensures that abuse of these APIs from external systems or aggressive agents will not impact the stability of the overall vault API system. Removing `allow_any_origin` hardens the CORS policy against unauthorized web frontends accessing the local vault API.
**Prevention:** Implement rate limiting middleware or check at the controller layer. Ensure CORS only allows intended localhost origins instead of any origin.
