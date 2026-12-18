export interface paths {
    "/api/v1/analytics/departments": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Current workload per department. */
        get: {
            parameters: {
                query?: {
                    from?: string;
                    to?: string;
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["DepartmentLoad"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/analytics/geography": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Issue density on a grid of about 1 km. */
        get: {
            parameters: {
                query?: {
                    from?: string;
                    to?: string;
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["GeoCell"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/analytics/performance": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Resolution time, overdue count and SLA compliance. */
        get: {
            parameters: {
                query?: {
                    from?: string;
                    to?: string;
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["PerformanceStats"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/analytics/requests": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Requests by status and category. */
        get: {
            parameters: {
                query?: {
                    from?: string;
                    to?: string;
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestBreakdown"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/analytics/satisfaction": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Citizen satisfaction ratings. */
        get: {
            parameters: {
                query?: {
                    from?: string;
                    to?: string;
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["SatisfactionStats"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/analytics/work-orders": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Work order completion rate. */
        get: {
            parameters: {
                query?: {
                    from?: string;
                    to?: string;
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderStats"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/assignments": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Assignments; field workers see only their own. */
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    user_id?: string;
                    work_order_id?: string;
                    from?: string;
                    to?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_Assignment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/assignments/{id}/cancel": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Assignment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/audit-logs": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Append-only audit trail. */
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    entity_type?: string;
                    entity_id?: string;
                    actor_id?: string;
                    action?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_AuditEntry"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/auth/change-password": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Change your password and revoke earlier tokens. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["ChangePasswordRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["AuthResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/auth/login": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Exchange email and password for an access token. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["LoginRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["AuthResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/auth/me": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Current user and permissions. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["MeResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        /** Update your own profile. */
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateProfileRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["User"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/auth/register": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Register a citizen account. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["RegisterRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["AuthResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/budgets": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Allocation, spend, commitments and utilisation per department. */
        get: {
            parameters: {
                query?: {
                    from?: string;
                    to?: string;
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["BudgetLine"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpsertBudgetRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Budget"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/categories": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Category"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateCategoryRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Category"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/categories/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateCategoryRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Category"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/coverage-areas": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["CoverageArea"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateCoverageAreaRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["CoverageArea"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/coverage-areas/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                204: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content?: never;
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crews": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Crew"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateCrewRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Crew"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crews/{id}/members": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["SetCrewMembersRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Crew"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/department-updates": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_DepartmentUpdate"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateDepartmentUpdateRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["DepartmentUpdate"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/departments": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Department"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateDepartmentRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Department"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/departments/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateDepartmentRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Department"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/equipment": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    status?: components["schemas"]["EquipmentStatus"];
                    department_id?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_Equipment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateEquipmentRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Equipment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/equipment/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateEquipmentRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Equipment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/equipment/{id}/bookings": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Booking"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/equipment/{id}/maintenance": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Maintenance"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateMaintenanceRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Maintenance"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/expenditures": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    department_id?: string;
                    work_order_id?: string;
                    category?: components["schemas"]["ExpenseCategory"];
                    fiscal_year?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_Expenditure"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        /** Record equipment, contractor or other spend. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateExpenditureRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Expenditure"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/inspections": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    status?: components["schemas"]["InspectionStatus"];
                    work_order_id?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_Inspection"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/inspections/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["InspectionDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/inspections/{id}/cancel": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["InspectionDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/inspections/{id}/results": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["InspectionResultRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["InspectionDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/materials": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_Material"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateMaterialRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Material"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/materials/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateMaterialRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Material"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/municipalities": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** All municipalities (platform administrators). */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Municipality"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateMunicipalityRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Municipality"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/municipality": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** The current municipality's profile and settings. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Municipality"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateMunicipalityRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Municipality"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/notifications": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    unread?: boolean;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_Notification"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/notifications/read-all": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["CountResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/notifications/{id}/read": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["CountResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/public/municipalities": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Municipalities open for citizen registration. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["PublicMunicipality"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List requests visible to you, with filtering, sorting and pagination. */
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    status?: components["schemas"]["RequestStatus"];
                    priority?: components["schemas"]["Priority"];
                    severity?: components["schemas"]["Severity"];
                    category_id?: string;
                    department_id?: string;
                    /** @description Case-insensitive text search over reference, title and address. */
                    q?: string;
                    /** @description Unsettled and past the resolution deadline. */
                    overdue?: boolean;
                    min_lat?: number;
                    max_lat?: number;
                    min_lng?: number;
                    max_lng?: number;
                    /** @description With `near_lng` and `radius_m`: only requests within the radius. */
                    near_lat?: number;
                    near_lng?: number;
                    radius_m?: number;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_ServiceRequest"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        /** Report a problem. Send `Idempotency-Key` to make retries safe (200 on replay). */
        post: {
            parameters: {
                query?: never;
                header?: {
                    "Idempotency-Key"?: string | null;
                };
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateServiceRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/escalate-overdue": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Run escalation now for this municipality (administrators). */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["CountResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        /** Citizen edit while submitted or when information was requested. */
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateServiceRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/requests/{id}/attachments": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Attachment"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        /** Register metadata for a file stored elsewhere; no bytes are uploaded here. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateAttachmentRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Attachment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/cancel": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["VersionedRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/comments": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Comment"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateCommentRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Comment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/duplicates": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Open requests that may describe the same problem (staff only). */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["DuplicateCandidate"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/history": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Status history. Citizens do not see which staff member acted. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["StatusChange"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/links": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestLink"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["LinkRequestsRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestLink"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/resolution": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Citizen confirms the resolution with a rating, or reopens the request. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["ResolutionRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/status": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Approve, reject, ask for information, mark duplicate or close. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["ChangeRequestStatus"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/requests/{id}/triage": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Categorise, prioritise and route. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["TriageRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RequestDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/roles": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** The role and permission matrix. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["RolePermissions"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/staff": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    role?: components["schemas"]["Role"];
                    department_id?: string;
                    skill?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_StaffMember"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/staff/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["StaffDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/staff/{id}/profile": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpsertStaffProfileRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["StaffMember"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/staff/{id}/shifts": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["SetShiftsRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Shift"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/staff/{id}/time-off": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateTimeOffRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["TimeOff"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/tasks/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        /** Update status, progress, time worked or assignee. */
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateTaskRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Task"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/users": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List users of the municipality. */
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    role?: components["schemas"]["Role"];
                    status?: components["schemas"]["AccountStatus"];
                    department_id?: string;
                    q?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_User"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        /** Create a staff or citizen account. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateUserRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["User"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/users/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["User"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        /** Change role, department, status or name. */
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateUserRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["User"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/work-orders": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: {
                    page?: number;
                    /** @description 1 to 100, default 20. */
                    per_page?: number;
                    sort?: string;
                    /** @description `asc` or `desc` (default). */
                    order?: string;
                    status?: components["schemas"]["WorkOrderStatus"];
                    department_id?: string;
                    q?: string;
                };
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Paged_WorkOrder"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        /** Create a work order, optionally from one or more approved requests. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateWorkOrderRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["UpdateWorkOrderRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        trace?: never;
    };
    "/api/v1/work-orders/{id}/approve": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Approve completion; resolves the linked requests. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["VersionedRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/assignments": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Assign a crew or a worker; double booking returns 409. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateAssignmentRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Assignment"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/costs": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Estimated against actual cost of a work order. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["CostSummary"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/defects": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Defect"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/equipment-bookings": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Reserve equipment for a work order; overlaps return 409. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateBookingRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Booking"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/history": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Status, assignment and change history of one work order. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["AuditEntry"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/inspections": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Schedule an inspection with its checklist. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["ScheduleInspectionRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["InspectionDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/material-usage": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["RecordUsageRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ResourceLine"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/materials": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Estimated against actual material usage. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ResourceLine"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["SetRequirementsRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ResourceLine"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/progress": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Progress"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateProgressRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Progress"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/requests": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["LinkWorkOrderRequests"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/rework": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Send submitted work back with a reason. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["ReworkRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/status": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Schedule, start, hold or cancel. */
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["ChangeWorkOrderStatus"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/submit-completion": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["SubmitCompletionRequest"];
                };
            };
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["WorkOrderDetail"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/work-orders/{id}/tasks": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: {
            parameters: {
                query?: never;
                header?: never;
                path: {
                    id: string;
                };
                cookie?: never;
            };
            requestBody: {
                content: {
                    "application/json": components["schemas"]["CreateTaskRequest"];
                };
            };
            responses: {
                201: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Task"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/workload": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Booked hours for the next seven days and open tasks, per field worker. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["Workload"][];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/health/live": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Process is running. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["HealthResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/health/ready": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Database is reachable. */
        get: {
            parameters: {
                query?: never;
                header?: never;
                path?: never;
                cookie?: never;
            };
            requestBody?: never;
            responses: {
                200: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["HealthResponse"];
                    };
                };
                503: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["HealthResponse"];
                    };
                };
                /** @description Error */
                default: {
                    headers: {
                        [name: string]: unknown;
                    };
                    content: {
                        "application/json": components["schemas"]["ErrorBody"];
                    };
                };
            };
        };
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
}
export type webhooks = Record<string, never>;
export interface components {
    schemas: {
        /** @enum {string} */
        AccountStatus: "active" | "suspended" | "deactivated";
        Assignment: {
            /** Format: uuid */
            crew_id?: string | null;
            /** Format: date-time */
            ends_at: string;
            /** Format: uuid */
            id: string;
            member_ids: string[];
            /** Format: date-time */
            starts_at: string;
            status: string;
            /** Format: uuid */
            user_id?: string | null;
            /** Format: uuid */
            work_order_id: string;
        };
        Attachment: {
            content_type: string;
            /** Format: date-time */
            created_at: string;
            file_name: string;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            request_id: string;
            /** Format: int64 */
            size_bytes: number;
            storage_key: string;
            /** Format: uuid */
            uploaded_by: string;
        };
        AuditEntry: {
            action: string;
            /** Format: uuid */
            actor_id?: string | null;
            /** Format: date-time */
            created_at: string;
            details: Record<string, never>;
            /** Format: uuid */
            entity_id?: string | null;
            entity_type: string;
            /** Format: int64 */
            id: number;
        };
        AuthResponse: {
            access_token: string;
            /** Format: int64 */
            expires_in: number;
            token_type: string;
            user: components["schemas"]["User"];
        };
        Booking: {
            /** Format: date-time */
            ends_at: string;
            /** Format: uuid */
            equipment_id: string;
            /** Format: uuid */
            id: string;
            /** Format: date-time */
            starts_at: string;
            /** Format: uuid */
            work_order_id: string;
        };
        Budget: {
            /** Format: int64 */
            allocated_cents: number;
            /** Format: uuid */
            department_id: string;
            /** Format: int32 */
            fiscal_year: number;
            /** Format: uuid */
            id: string;
        };
        BudgetLine: {
            /** Format: int64 */
            allocated_cents: number;
            /**
             * Format: int64
             * @description Estimated cost of work orders that are not yet completed or cancelled.
             */
            committed_cents: number;
            /** Format: uuid */
            department_id: string;
            department_name: string;
            /** Format: int32 */
            fiscal_year: number;
            /** Format: int64 */
            remaining_cents: number;
            /** Format: int64 */
            spent_cents: number;
            /** Format: double */
            utilization_percent?: number | null;
        };
        Category: {
            active: boolean;
            code: string;
            default_priority: components["schemas"]["Priority"];
            /** Format: uuid */
            department_id: string;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            municipality_id: string;
            name: string;
            /** Format: int32 */
            sla_resolution_hours: number;
            /** Format: int32 */
            sla_response_hours: number;
        };
        ChangePasswordRequest: {
            current_password: string;
            new_password: string;
        };
        ChangeRequestStatus: {
            /**
             * Format: uuid
             * @description Required for `duplicate`.
             */
            duplicate_of?: string | null;
            /** @description Required for `rejected` and `info_requested`; shown to the citizen. */
            note?: string | null;
            status: components["schemas"]["RequestStatus"];
            /** Format: int32 */
            version: number;
        };
        /** @description Allowed targets: `scheduled`, `in_progress`, `on_hold`, `cancelled`. */
        ChangeWorkOrderStatus: {
            status: components["schemas"]["WorkOrderStatus"];
            /** Format: int32 */
            version: number;
        };
        ChecklistInput: {
            label: string;
            required: boolean;
        };
        Comment: {
            /** Format: uuid */
            author_id: string;
            author_name: string;
            author_role: components["schemas"]["Role"];
            body: string;
            /** Format: date-time */
            created_at: string;
            /** Format: uuid */
            id: string;
            internal: boolean;
            /** Format: uuid */
            request_id: string;
        };
        CostSummary: {
            /** Format: int64 */
            actual_labor_cost_cents: number;
            /** Format: int64 */
            actual_material_cost_cents: number;
            /** Format: int64 */
            actual_other_cost_cents: number;
            /** Format: int64 */
            actual_total_cents: number;
            /** Format: int64 */
            estimated_cost_cents: number;
            materials: components["schemas"]["ResourceLine"][];
            /** Format: int64 */
            planned_material_cost_cents: number;
            /**
             * Format: int64
             * @description Actual minus estimate; positive means over budget.
             */
            variance_cents: number;
        };
        CountResponse: {
            /** Format: int64 */
            count: number;
        };
        CountRow: {
            /** Format: int64 */
            count: number;
            key: string;
            label: string;
        };
        CoverageArea: {
            /** Format: uuid */
            department_id: string;
            /** Format: uuid */
            id: string;
            /** Format: double */
            max_lat: number;
            /** Format: double */
            max_lng: number;
            /** Format: double */
            min_lat: number;
            /** Format: double */
            min_lng: number;
            name: string;
        };
        /** @description Exactly one of `crew_id` and `user_id`. */
        CreateAssignmentRequest: {
            /** Format: uuid */
            crew_id?: string | null;
            /** Format: date-time */
            ends_at: string;
            /** Format: date-time */
            starts_at: string;
            /** Format: uuid */
            user_id?: string | null;
        };
        CreateAttachmentRequest: {
            content_type: string;
            file_name: string;
            /** Format: int64 */
            size_bytes: number;
            storage_key: string;
        };
        CreateBookingRequest: {
            /** Format: date-time */
            ends_at: string;
            /** Format: uuid */
            equipment_id: string;
            /** Format: date-time */
            starts_at: string;
        };
        CreateCategoryRequest: {
            code: string;
            default_priority: components["schemas"]["Priority"];
            /** Format: uuid */
            department_id: string;
            name: string;
            /** Format: int32 */
            sla_resolution_hours: number;
            /** Format: int32 */
            sla_response_hours: number;
        };
        CreateCommentRequest: {
            body: string;
            /** @description Staff-only note; ignored visibility is never granted to citizens. */
            internal?: boolean | null;
        };
        CreateCoverageAreaRequest: {
            /** Format: uuid */
            department_id: string;
            /** Format: double */
            max_lat: number;
            /** Format: double */
            max_lng: number;
            /** Format: double */
            min_lat: number;
            /** Format: double */
            min_lng: number;
            name: string;
        };
        CreateCrewRequest: {
            /** Format: uuid */
            department_id: string;
            name: string;
        };
        CreateDepartmentRequest: {
            code: string;
            description?: string | null;
            name: string;
        };
        CreateDepartmentUpdateRequest: {
            body: string;
            /** Format: uuid */
            department_id: string;
            title: string;
        };
        CreateEquipmentRequest: {
            asset_tag: string;
            /** Format: uuid */
            department_id: string;
            kind: string;
            name: string;
        };
        CreateExpenditureRequest: {
            /** Format: int64 */
            amount_cents: number;
            category: components["schemas"]["ExpenseCategory"];
            /** Format: uuid */
            department_id: string;
            description: string;
            /** Format: date */
            incurred_on?: string | null;
            /** Format: uuid */
            work_order_id?: string | null;
        };
        CreateMaintenanceRequest: {
            /** Format: int64 */
            cost_cents: number;
            description: string;
            /** Format: date */
            performed_on: string;
        };
        CreateMaterialRequest: {
            name: string;
            sku: string;
            /** Format: int64 */
            stock_quantity: number;
            unit: string;
            /** Format: int64 */
            unit_cost_cents: number;
        };
        CreateMunicipalityRequest: {
            code: string;
            contact_email: string;
            name: string;
            region?: string | null;
            timezone?: string | null;
        };
        CreateProgressRequest: {
            note: string;
            /** Format: uuid */
            task_id?: string | null;
        };
        CreateServiceRequest: {
            address: string;
            /** Format: uuid */
            category_id: string;
            description: string;
            /** Format: double */
            latitude?: number | null;
            /** Format: double */
            longitude?: number | null;
            severity?: null | components["schemas"]["Severity"];
            title: string;
        };
        CreateTaskRequest: {
            /** Format: uuid */
            assigned_user_id?: string | null;
            description?: string | null;
            /** Format: int32 */
            estimated_minutes?: number | null;
            title: string;
        };
        CreateTimeOffRequest: {
            /** Format: date-time */
            ends_at: string;
            reason: string;
            /** Format: date-time */
            starts_at: string;
        };
        CreateUserRequest: {
            /** Format: uuid */
            department_id?: string | null;
            email: string;
            full_name: string;
            password: string;
            role: components["schemas"]["Role"];
        };
        CreateWorkOrderRequest: {
            /** Format: uuid */
            department_id: string;
            /** Format: int64 */
            estimated_cost_cents?: number | null;
            /** Format: date-time */
            planned_end?: string | null;
            /** Format: date-time */
            planned_start?: string | null;
            priority: components["schemas"]["Priority"];
            /** @description Approved requests of the same department. */
            request_ids: string[];
            /** @description Defaults to true. */
            requires_inspection?: boolean | null;
            scope: string;
            title: string;
        };
        Crew: {
            active: boolean;
            /** Format: uuid */
            department_id: string;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            lead_user_id?: string | null;
            member_ids: string[];
            name: string;
        };
        Defect: {
            /** Format: date-time */
            created_at: string;
            description: string;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            inspection_id: string;
            /** Format: date-time */
            resolved_at?: string | null;
            severity: components["schemas"]["Severity"];
            status: string;
            /** Format: uuid */
            work_order_id: string;
        };
        DefectInput: {
            description: string;
            severity: components["schemas"]["Severity"];
        };
        Department: {
            active: boolean;
            code: string;
            description: string;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            municipality_id: string;
            name: string;
        };
        DepartmentLoad: {
            /** Format: int64 */
            active_field_workers: number;
            /** Format: uuid */
            department_id: string;
            department_name: string;
            /** Format: int64 */
            open_requests: number;
            /** Format: int64 */
            open_work_orders: number;
            /** Format: int64 */
            overdue_requests: number;
        };
        DepartmentUpdate: {
            body: string;
            /** Format: date-time */
            created_at: string;
            /** Format: uuid */
            department_id: string;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            published_by: string;
            title: string;
        };
        DuplicateCandidate: {
            address: string;
            /** Format: date-time */
            created_at: string;
            /** Format: double */
            distance_m?: number | null;
            /** Format: uuid */
            id: string;
            reference: string;
            /**
             * Format: float
             * @description Trigram similarity of title and description, 0 to 1.
             */
            similarity: number;
            status: components["schemas"]["RequestStatus"];
            title: string;
        };
        Equipment: {
            asset_tag: string;
            /** Format: uuid */
            department_id: string;
            /** Format: uuid */
            id: string;
            kind: string;
            name: string;
            status: components["schemas"]["EquipmentStatus"];
        };
        /** @enum {string} */
        EquipmentStatus: "available" | "maintenance" | "retired";
        /** @description The body of every error response. */
        ErrorBody: {
            error: components["schemas"]["ErrorDetail"];
        };
        ErrorDetail: {
            code: string;
            details?: unknown;
            message: string;
        };
        Expenditure: {
            /** Format: int64 */
            amount_cents: number;
            category: components["schemas"]["ExpenseCategory"];
            /** Format: uuid */
            department_id: string;
            description: string;
            /** Format: uuid */
            id: string;
            /** Format: date */
            incurred_on: string;
            /** Format: uuid */
            recorded_by: string;
            /** Format: uuid */
            work_order_id?: string | null;
        };
        /** @enum {string} */
        ExpenseCategory: "material" | "labor" | "equipment" | "contractor" | "other";
        Feedback: {
            comment?: string | null;
            /** Format: date-time */
            created_at: string;
            /** Format: int32 */
            rating: number;
            /** Format: uuid */
            request_id: string;
        };
        GeoCell: {
            /**
             * Format: double
             * @description Cell centre, rounded to two decimal places (about 1 km).
             */
            latitude: number;
            /** Format: double */
            longitude: number;
            /** Format: int64 */
            open: number;
            /** Format: int64 */
            total: number;
        };
        HealthResponse: {
            status: string;
        };
        Inspection: {
            /** Format: date-time */
            completed_at?: string | null;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            inspector_id: string;
            /** Format: date-time */
            scheduled_at: string;
            status: components["schemas"]["InspectionStatus"];
            summary?: string | null;
            /** Format: uuid */
            work_order_id: string;
        };
        InspectionDetail: components["schemas"]["Inspection"] & {
            defects: components["schemas"]["Defect"][];
            items: components["schemas"]["InspectionItem"][];
        };
        InspectionItem: {
            /** Format: uuid */
            id: string;
            label: string;
            note?: string | null;
            /** Format: int32 */
            position: number;
            required: boolean;
            result: components["schemas"]["ItemResult"];
        };
        /** @description The inspection fails if any item fails or any defect is reported. */
        InspectionResultRequest: {
            defects: components["schemas"]["DefectInput"][];
            items: components["schemas"]["ItemResultInput"][];
            summary: string;
        };
        /** @enum {string} */
        InspectionStatus: "scheduled" | "passed" | "failed" | "cancelled";
        /** @enum {string} */
        ItemResult: "pending" | "pass" | "fail" | "not_applicable";
        ItemResultInput: {
            /** Format: uuid */
            item_id: string;
            note?: string | null;
            result: components["schemas"]["ItemResult"];
        };
        LinkRequestsRequest: {
            link_type: components["schemas"]["LinkType"];
            /** Format: uuid */
            related_request_id: string;
        };
        /** @enum {string} */
        LinkType: "duplicate" | "related";
        LinkWorkOrderRequests: {
            request_ids: string[];
        };
        LinkedRequest: {
            /** Format: uuid */
            id: string;
            reference: string;
            status: components["schemas"]["RequestStatus"];
            title: string;
        };
        LoginRequest: {
            email: string;
            password: string;
        };
        Maintenance: {
            /** Format: int64 */
            cost_cents: number;
            description: string;
            /** Format: uuid */
            equipment_id: string;
            /** Format: uuid */
            id: string;
            /** Format: date */
            performed_on: string;
        };
        Material: {
            /** Format: uuid */
            id: string;
            name: string;
            sku: string;
            /** Format: int64 */
            stock_quantity: number;
            unit: string;
            /** Format: int64 */
            unit_cost_cents: number;
        };
        MeResponse: {
            permissions: components["schemas"]["Permission"][];
            user: components["schemas"]["User"];
        };
        Municipality: {
            active: boolean;
            auto_escalation: boolean;
            code: string;
            contact_email: string;
            /** Format: int32 */
            duplicate_radius_m: number;
            /** Format: int32 */
            duplicate_window_days: number;
            /** Format: uuid */
            id: string;
            name: string;
            region: string;
            timezone: string;
        };
        Notification: {
            body: string;
            /** Format: date-time */
            created_at: string;
            /** Format: uuid */
            id: string;
            kind: string;
            /** Format: date-time */
            read_at?: string | null;
            /** Format: uuid */
            request_id?: string | null;
            title: string;
        };
        PageInfo: {
            /** Format: int32 */
            page: number;
            /** Format: int32 */
            per_page: number;
            /** Format: int64 */
            total: number;
            /** Format: int64 */
            total_pages: number;
        };
        Paged_Assignment: {
            data: {
                /** Format: uuid */
                crew_id?: string | null;
                /** Format: date-time */
                ends_at: string;
                /** Format: uuid */
                id: string;
                member_ids: string[];
                /** Format: date-time */
                starts_at: string;
                status: string;
                /** Format: uuid */
                user_id?: string | null;
                /** Format: uuid */
                work_order_id: string;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_AuditEntry: {
            data: {
                action: string;
                /** Format: uuid */
                actor_id?: string | null;
                /** Format: date-time */
                created_at: string;
                details: Record<string, never>;
                /** Format: uuid */
                entity_id?: string | null;
                entity_type: string;
                /** Format: int64 */
                id: number;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_DepartmentUpdate: {
            data: {
                body: string;
                /** Format: date-time */
                created_at: string;
                /** Format: uuid */
                department_id: string;
                /** Format: uuid */
                id: string;
                /** Format: uuid */
                published_by: string;
                title: string;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_Equipment: {
            data: {
                asset_tag: string;
                /** Format: uuid */
                department_id: string;
                /** Format: uuid */
                id: string;
                kind: string;
                name: string;
                status: components["schemas"]["EquipmentStatus"];
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_Expenditure: {
            data: {
                /** Format: int64 */
                amount_cents: number;
                category: components["schemas"]["ExpenseCategory"];
                /** Format: uuid */
                department_id: string;
                description: string;
                /** Format: uuid */
                id: string;
                /** Format: date */
                incurred_on: string;
                /** Format: uuid */
                recorded_by: string;
                /** Format: uuid */
                work_order_id?: string | null;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_Inspection: {
            data: {
                /** Format: date-time */
                completed_at?: string | null;
                /** Format: uuid */
                id: string;
                /** Format: uuid */
                inspector_id: string;
                /** Format: date-time */
                scheduled_at: string;
                status: components["schemas"]["InspectionStatus"];
                summary?: string | null;
                /** Format: uuid */
                work_order_id: string;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_Material: {
            data: {
                /** Format: uuid */
                id: string;
                name: string;
                sku: string;
                /** Format: int64 */
                stock_quantity: number;
                unit: string;
                /** Format: int64 */
                unit_cost_cents: number;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_Notification: {
            data: {
                body: string;
                /** Format: date-time */
                created_at: string;
                /** Format: uuid */
                id: string;
                kind: string;
                /** Format: date-time */
                read_at?: string | null;
                /** Format: uuid */
                request_id?: string | null;
                title: string;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_ServiceRequest: {
            data: {
                address: string;
                /** Format: uuid */
                category_id: string;
                /** Format: uuid */
                citizen_id: string;
                /** Format: date-time */
                created_at: string;
                /** Format: uuid */
                department_id: string;
                description: string;
                /** Format: int32 */
                escalation_level: number;
                /** Format: date-time */
                first_responded_at?: string | null;
                /** Format: uuid */
                id: string;
                /** Format: double */
                latitude?: number | null;
                /** Format: double */
                longitude?: number | null;
                /** Format: uuid */
                municipality_id: string;
                priority: components["schemas"]["Priority"];
                reference: string;
                /** Format: date-time */
                resolution_due_at: string;
                /** Format: date-time */
                resolved_at?: string | null;
                /** Format: date-time */
                response_due_at: string;
                severity: components["schemas"]["Severity"];
                status: components["schemas"]["RequestStatus"];
                title: string;
                /** Format: date-time */
                updated_at: string;
                /** Format: int32 */
                version: number;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_StaffMember: {
            data: {
                /** Format: uuid */
                department_id?: string | null;
                email: string;
                full_name: string;
                /**
                 * Format: int64
                 * @description Null unless you may view finance data or the record is your own.
                 */
                hourly_rate_cents?: number | null;
                /** Format: uuid */
                id: string;
                job_title: string;
                role: components["schemas"]["Role"];
                skills: string[];
                status: components["schemas"]["AccountStatus"];
                /** Format: int32 */
                weekly_capacity_hours: number;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_User: {
            data: {
                address?: string | null;
                /** Format: date-time */
                created_at: string;
                /** Format: uuid */
                department_id?: string | null;
                email: string;
                full_name: string;
                /** Format: uuid */
                id: string;
                /** Format: uuid */
                municipality_id?: string | null;
                phone?: string | null;
                role: components["schemas"]["Role"];
                status: components["schemas"]["AccountStatus"];
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        Paged_WorkOrder: {
            data: {
                /** Format: uuid */
                approved_by?: string | null;
                /** Format: date-time */
                completed_at?: string | null;
                completion_notes?: string | null;
                /** Format: date-time */
                created_at: string;
                /** Format: uuid */
                department_id: string;
                /** Format: int64 */
                estimated_cost_cents: number;
                /** Format: uuid */
                id: string;
                /** Format: uuid */
                municipality_id: string;
                /** Format: date-time */
                planned_end?: string | null;
                /** Format: date-time */
                planned_start?: string | null;
                priority: components["schemas"]["Priority"];
                reference: string;
                requires_inspection: boolean;
                scope: string;
                /** Format: date-time */
                started_at?: string | null;
                status: components["schemas"]["WorkOrderStatus"];
                /** Format: date-time */
                submitted_at?: string | null;
                title: string;
                /** Format: int32 */
                version: number;
            }[];
            pagination: components["schemas"]["PageInfo"];
        };
        PerformanceStats: {
            /** Format: double */
            average_resolution_hours?: number | null;
            /** Format: int64 */
            open_overdue_count: number;
            /** Format: double */
            resolution_sla_compliance_percent?: number | null;
            /** Format: int64 */
            resolved_count: number;
            /** Format: int64 */
            resolved_within_sla: number;
        };
        /** @enum {string} */
        Permission: "manage_municipalities" | "manage_admin_settings" | "manage_departments" | "manage_users" | "view_staff" | "create_request" | "view_requests" | "triage_requests" | "comment_requests" | "submit_feedback" | "view_work_orders" | "manage_work_orders" | "approve_completion" | "update_progress" | "manage_workforce" | "view_resources" | "manage_resources" | "record_usage" | "view_inspections" | "schedule_inspections" | "perform_inspections" | "view_finance" | "manage_budgets" | "record_expenditure" | "publish_updates" | "view_analytics" | "view_audit";
        /** @enum {string} */
        Priority: "low" | "medium" | "high" | "urgent";
        Progress: {
            /** Format: uuid */
            author_id: string;
            author_name: string;
            /** Format: date-time */
            created_at: string;
            /** Format: int64 */
            id: number;
            note: string;
            /** Format: uuid */
            task_id?: string | null;
        };
        PublicMunicipality: {
            code: string;
            name: string;
            region: string;
        };
        RecordUsageRequest: {
            /** Format: uuid */
            material_id: string;
            /** Format: int64 */
            quantity: number;
        };
        RegisterRequest: {
            email: string;
            full_name: string;
            municipality_code: string;
            password: string;
            phone?: string | null;
        };
        RequestBreakdown: {
            by_category: components["schemas"]["CountRow"][];
            by_status: components["schemas"]["CountRow"][];
            /** Format: int64 */
            total: number;
        };
        RequestDetail: components["schemas"]["ServiceRequest"] & {
            feedback?: null | components["schemas"]["Feedback"];
            /** @description Filled on creation: open requests that may describe the same problem. */
            possible_duplicates: components["schemas"]["DuplicateCandidate"][];
            resolution_sla: components["schemas"]["SlaState"];
            response_sla: components["schemas"]["SlaState"];
            /** Format: uuid */
            work_order_id?: string | null;
        };
        RequestLink: {
            /** Format: date-time */
            created_at: string;
            link_type: components["schemas"]["LinkType"];
            /** Format: uuid */
            related_request_id: string;
            /** Format: uuid */
            request_id: string;
        };
        /** @enum {string} */
        RequestStatus: "submitted" | "under_review" | "info_requested" | "approved" | "rejected" | "in_progress" | "resolved" | "closed" | "cancelled" | "duplicate";
        RequirementInput: {
            /** Format: int64 */
            estimated_quantity: number;
            /** Format: uuid */
            material_id: string;
        };
        /** @description `confirmed: false` reopens the request for review. */
        ResolutionRequest: {
            comment?: string | null;
            confirmed: boolean;
            /** Format: int32 */
            rating?: number | null;
        };
        ResourceLine: {
            /** Format: int64 */
            actual_cost_cents: number;
            /** Format: int64 */
            actual_quantity: number;
            /** Format: int64 */
            estimated_cost_cents: number;
            /** Format: int64 */
            estimated_quantity: number;
            /** Format: uuid */
            material_id: string;
            name: string;
            sku: string;
            unit: string;
        };
        ReworkRequest: {
            reason: string;
            /** Format: int32 */
            version: number;
        };
        /** @enum {string} */
        Role: "platform_admin" | "municipal_admin" | "department_manager" | "dispatcher" | "field_worker" | "inspector" | "citizen" | "auditor";
        RolePermissions: {
            permissions: components["schemas"]["Permission"][];
            role: components["schemas"]["Role"];
        };
        SatisfactionStats: {
            /** Format: double */
            average_rating?: number | null;
            by_rating: components["schemas"]["CountRow"][];
            /** Format: int64 */
            responses: number;
        };
        ScheduleInspectionRequest: {
            /** Format: uuid */
            inspector_id: string;
            items: components["schemas"]["ChecklistInput"][];
            /** Format: date-time */
            scheduled_at: string;
        };
        ServiceRequest: {
            address: string;
            /** Format: uuid */
            category_id: string;
            /** Format: uuid */
            citizen_id: string;
            /** Format: date-time */
            created_at: string;
            /** Format: uuid */
            department_id: string;
            description: string;
            /** Format: int32 */
            escalation_level: number;
            /** Format: date-time */
            first_responded_at?: string | null;
            /** Format: uuid */
            id: string;
            /** Format: double */
            latitude?: number | null;
            /** Format: double */
            longitude?: number | null;
            /** Format: uuid */
            municipality_id: string;
            priority: components["schemas"]["Priority"];
            reference: string;
            /** Format: date-time */
            resolution_due_at: string;
            /** Format: date-time */
            resolved_at?: string | null;
            /** Format: date-time */
            response_due_at: string;
            severity: components["schemas"]["Severity"];
            status: components["schemas"]["RequestStatus"];
            title: string;
            /** Format: date-time */
            updated_at: string;
            /** Format: int32 */
            version: number;
        };
        SetCrewMembersRequest: {
            /** Format: uuid */
            lead_user_id?: string | null;
            member_ids: string[];
        };
        SetRequirementsRequest: {
            items: components["schemas"]["RequirementInput"][];
        };
        SetShiftsRequest: {
            shifts: components["schemas"]["ShiftInput"][];
        };
        /** @enum {string} */
        Severity: "minor" | "moderate" | "major" | "critical";
        Shift: {
            end_time: string;
            start_time: string;
            /**
             * Format: int32
             * @description ISO weekday, 1 = Monday.
             */
            weekday: number;
        };
        ShiftInput: {
            end_time: string;
            /** @description `HH:MM:SS`, in the municipality's local time. */
            start_time: string;
            /** Format: int32 */
            weekday: number;
        };
        /** @enum {string} */
        SlaState: "on_track" | "due_soon" | "breached" | "met";
        StaffDetail: components["schemas"]["StaffMember"] & {
            shifts: components["schemas"]["Shift"][];
            upcoming_time_off: components["schemas"]["TimeOff"][];
        };
        StaffMember: {
            /** Format: uuid */
            department_id?: string | null;
            email: string;
            full_name: string;
            /**
             * Format: int64
             * @description Null unless you may view finance data or the record is your own.
             */
            hourly_rate_cents?: number | null;
            /** Format: uuid */
            id: string;
            job_title: string;
            role: components["schemas"]["Role"];
            skills: string[];
            status: components["schemas"]["AccountStatus"];
            /** Format: int32 */
            weekly_capacity_hours: number;
        };
        StatusChange: {
            /** Format: uuid */
            changed_by?: string | null;
            /** Format: date-time */
            created_at: string;
            from_status?: null | components["schemas"]["RequestStatus"];
            /** Format: int64 */
            id: number;
            note?: string | null;
            to_status: components["schemas"]["RequestStatus"];
        };
        SubmitCompletionRequest: {
            completion_notes: string;
            /** Format: int32 */
            version: number;
        };
        Task: {
            /** Format: int32 */
            actual_minutes: number;
            /** Format: uuid */
            assigned_user_id?: string | null;
            description: string;
            /** Format: int32 */
            estimated_minutes: number;
            /** Format: uuid */
            id: string;
            /** Format: int32 */
            progress_percent: number;
            status: components["schemas"]["TaskStatus"];
            title: string;
            /** Format: uuid */
            work_order_id: string;
        };
        /** @enum {string} */
        TaskStatus: "pending" | "in_progress" | "done" | "skipped";
        TimeOff: {
            /** Format: date-time */
            ends_at: string;
            /** Format: uuid */
            id: string;
            reason: string;
            /** Format: date-time */
            starts_at: string;
            /** Format: uuid */
            user_id: string;
        };
        TriageRequest: {
            /** Format: uuid */
            category_id?: string | null;
            /** Format: uuid */
            department_id?: string | null;
            priority?: null | components["schemas"]["Priority"];
            severity?: null | components["schemas"]["Severity"];
            /** Format: int32 */
            version: number;
        };
        UpdateCategoryRequest: {
            active?: boolean | null;
            default_priority?: null | components["schemas"]["Priority"];
            /** Format: uuid */
            department_id?: string | null;
            name?: string | null;
            /** Format: int32 */
            sla_resolution_hours?: number | null;
            /** Format: int32 */
            sla_response_hours?: number | null;
        };
        UpdateDepartmentRequest: {
            active?: boolean | null;
            description?: string | null;
            name?: string | null;
        };
        UpdateEquipmentRequest: {
            name?: string | null;
            status?: null | components["schemas"]["EquipmentStatus"];
        };
        UpdateMaterialRequest: {
            /**
             * Format: int64
             * @description Added to current stock.
             */
            restock_quantity?: number | null;
            /** Format: int64 */
            unit_cost_cents?: number | null;
        };
        UpdateMunicipalityRequest: {
            auto_escalation?: boolean | null;
            contact_email?: string | null;
            /** Format: int32 */
            duplicate_radius_m?: number | null;
            /** Format: int32 */
            duplicate_window_days?: number | null;
            name?: string | null;
        };
        UpdateProfileRequest: {
            address?: string | null;
            full_name?: string | null;
            phone?: string | null;
        };
        UpdateServiceRequest: {
            address?: string | null;
            description?: string | null;
            /** Format: double */
            latitude?: number | null;
            /** Format: double */
            longitude?: number | null;
            title?: string | null;
            /** Format: int32 */
            version: number;
        };
        /**
         * @description Field workers may change only `status`, `progress_percent`, `minutes_worked` and `note`
         *     on tasks assigned to them.
         */
        UpdateTaskRequest: {
            /** Format: uuid */
            assigned_user_id?: string | null;
            /**
             * Format: int32
             * @description Added to the task's actual time and charged as labour.
             */
            minutes_worked?: number | null;
            note?: string | null;
            /** Format: int32 */
            progress_percent?: number | null;
            status?: null | components["schemas"]["TaskStatus"];
        };
        /** @description `department_id` is replaced whenever `role` or `department_id` is supplied. */
        UpdateUserRequest: {
            /** Format: uuid */
            department_id?: string | null;
            full_name?: string | null;
            role?: null | components["schemas"]["Role"];
            status?: null | components["schemas"]["AccountStatus"];
        };
        UpdateWorkOrderRequest: {
            /** Format: int64 */
            estimated_cost_cents?: number | null;
            /** Format: date-time */
            planned_end?: string | null;
            /** Format: date-time */
            planned_start?: string | null;
            priority?: null | components["schemas"]["Priority"];
            scope?: string | null;
            title?: string | null;
            /** Format: int32 */
            version: number;
        };
        UpsertBudgetRequest: {
            /** Format: int64 */
            allocated_cents: number;
            /** Format: uuid */
            department_id: string;
            /** Format: int32 */
            fiscal_year: number;
        };
        UpsertStaffProfileRequest: {
            /** Format: int64 */
            hourly_rate_cents: number;
            job_title: string;
            skills: string[];
            /** Format: int32 */
            weekly_capacity_hours: number;
        };
        User: {
            address?: string | null;
            /** Format: date-time */
            created_at: string;
            /** Format: uuid */
            department_id?: string | null;
            email: string;
            full_name: string;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            municipality_id?: string | null;
            phone?: string | null;
            role: components["schemas"]["Role"];
            status: components["schemas"]["AccountStatus"];
        };
        VersionedRequest: {
            /** Format: int32 */
            version: number;
        };
        WorkOrder: {
            /** Format: uuid */
            approved_by?: string | null;
            /** Format: date-time */
            completed_at?: string | null;
            completion_notes?: string | null;
            /** Format: date-time */
            created_at: string;
            /** Format: uuid */
            department_id: string;
            /** Format: int64 */
            estimated_cost_cents: number;
            /** Format: uuid */
            id: string;
            /** Format: uuid */
            municipality_id: string;
            /** Format: date-time */
            planned_end?: string | null;
            /** Format: date-time */
            planned_start?: string | null;
            priority: components["schemas"]["Priority"];
            reference: string;
            requires_inspection: boolean;
            scope: string;
            /** Format: date-time */
            started_at?: string | null;
            status: components["schemas"]["WorkOrderStatus"];
            /** Format: date-time */
            submitted_at?: string | null;
            title: string;
            /** Format: int32 */
            version: number;
        };
        WorkOrderDetail: components["schemas"]["WorkOrder"] & {
            assignments: components["schemas"]["Assignment"][];
            requests: components["schemas"]["LinkedRequest"][];
            tasks: components["schemas"]["Task"][];
        };
        WorkOrderStats: {
            by_status: components["schemas"]["CountRow"][];
            /** Format: int64 */
            cancelled: number;
            /** Format: int64 */
            completed: number;
            /**
             * Format: double
             * @description Completed as a share of work orders that were not cancelled.
             */
            completion_rate_percent?: number | null;
            /** Format: int64 */
            total: number;
        };
        /** @enum {string} */
        WorkOrderStatus: "draft" | "scheduled" | "in_progress" | "on_hold" | "pending_inspection" | "rework" | "completed" | "cancelled";
        Workload: {
            /** Format: uuid */
            department_id?: string | null;
            full_name: string;
            /** Format: int64 */
            open_tasks: number;
            /** Format: double */
            scheduled_hours_next_7_days: number;
            /** Format: uuid */
            user_id: string;
            /** Format: int32 */
            weekly_capacity_hours: number;
        };
    };
    responses: never;
    parameters: never;
    requestBodies: never;
    headers: never;
    pathItems: never;
}
export type $defs = Record<string, never>;
export type operations = Record<string, never>;
