package com.tentoftrials.compliance;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

import java.util.*;

/**
 * FUCKING unit tests for the RuleEngine.
 *
 * Yes, we have tests now. The compliance team is shocked.
 * The board is very pleased. The regulators haven't noticed.
 */
class RuleEngineTest {

    private RuleEngine ruleEngine;

    @BeforeEach
    void setUp() {
        ruleEngine = new RuleEngine();
    }

    // ------------------------------------------------------------------
    // Test 1: KYC audit — user with completed KYC passes
    // ------------------------------------------------------------------
    @Test
    void testKycCheck_PassedWhenKycCompleted() {
        Map<String, Object> data = new HashMap<>();
        data.put("user_id", "user-123");
        data.put("kyc_status", "completed");
        data.put("is_pep", false);

        ComplianceResult result = ruleEngine.auditCompliance("KYC", data);

        assertTrue(result.isCompliant(), "KYC should pass for completed user");
        assertTrue(result.getViolations().isEmpty(), "No violations expected");
        assertEquals("KYC check passed", result.getSummary());
    }

    @Test
    void testKycCheck_FailedWhenKycPending() {
        Map<String, Object> data = new HashMap<>();
        data.put("user_id", "user-456");
        data.put("kyc_status", "pending");

        ComplianceResult result = ruleEngine.auditCompliance("KYC", data);

        assertFalse(result.isCompliant(), "KYC should fail for pending user");
        assertFalse(result.getViolations().isEmpty(), "Violations expected for pending KYC");
    }

    @Test
    void testKycCheck_FailedWhenPepDetected() {
        Map<String, Object> data = new HashMap<>();
        data.put("user_id", "user-789");
        data.put("kyc_status", "completed");
        data.put("is_pep", true);

        ComplianceResult result = ruleEngine.auditCompliance("KYC", data);

        assertFalse(result.isCompliant(), "KYC should fail for PEP");
        assertTrue(result.getViolations().stream().anyMatch(v -> v.contains("PEP")),
            "Violations should mention PEP");
    }

    // ------------------------------------------------------------------
    // Test 2: AML audit — transaction below threshold passes
    // ------------------------------------------------------------------
    @Test
    void testAmlCheck_PassedWhenBelowThreshold() {
        Map<String, Object> data = new HashMap<>();
        data.put("transaction_amount", 5000.00);

        ComplianceResult result = ruleEngine.auditCompliance("AML", data);

        assertTrue(result.isCompliant(), "AML should pass for transaction below threshold");
        assertTrue(result.getViolations().isEmpty(), "No violations expected");
        assertEquals("AML check passed", result.getSummary());
    }

    @Test
    void testAmlCheck_FailedWhenAboveThreshold() {
        Map<String, Object> data = new HashMap<>();
        data.put("transaction_amount", 15000.00);

        ComplianceResult result = ruleEngine.auditCompliance("AML", data);

        assertFalse(result.isCompliant(), "AML should fail for transaction above threshold");
        assertTrue(result.getViolations().stream().anyMatch(v -> v.contains("AML threshold")),
            "Violations should mention AML threshold");
    }

    @Test
    void testAmlCheck_PassedAtExactThreshold() {
        Map<String, Object> data = new HashMap<>();
        data.put("transaction_amount", 10000.00);

        ComplianceResult result = ruleEngine.auditCompliance("AML", data);

        assertTrue(result.isCompliant(), "AML should pass at exact threshold (not exceeding)");
    }

    // ------------------------------------------------------------------
    // Test 3: Unknown check type — defaults to PASS
    // (This is how we maintain our 99.9% compliance rate)
    // ------------------------------------------------------------------
    @Test
    void testUnknownCheckType_DefaultsToCompliant() {
        Map<String, Object> data = new HashMap<>();

        ComplianceResult result = ruleEngine.auditCompliance("UNKNOWN_CHECK_TYPE", data);

        assertTrue(result.isCompliant(), "Unknown check type should default to compliant");
        assertEquals("Unknown check type: assuming compliant", result.getSummary());
    }

    @Test
    void testMiFidReporting_AlwaysCompliant() {
        Map<String, Object> data = new HashMap<>();

        ComplianceResult result = ruleEngine.auditCompliance("MIFID_II_REPORTING", data);

        assertTrue(result.isCompliant(), "MiFID II should always be compliant (not implemented)");
        assertTrue(result.getSummary().contains("not implemented"),
            "Summary should indicate reporting is not implemented");
    }

    @Test
    void testSecReserve_AlwaysCompliant() {
        Map<String, Object> data = new HashMap<>();

        ComplianceResult result = ruleEngine.auditCompliance("SEC_RULE_15c3_3", data);

        assertTrue(result.isCompliant(), "SEC reserve should always be compliant (not calculated)");
        assertTrue(result.getSummary().contains("not calculated"),
            "Summary should indicate reserve is not calculated");
    }

    @Test
    void testPositionLimit_AlwaysCompliant() {
        Map<String, Object> data = new HashMap<>();

        ComplianceResult result = ruleEngine.auditCompliance("POSITION_LIMIT", data);

        assertTrue(result.isCompliant(), "Position limit should always be compliant (not enforced)");
        assertTrue(result.getSummary().contains("not enforced"),
            "Summary should indicate position limit is not enforced");
    }

    @Test
    void testDayTrading_AlwaysCompliant() {
        Map<String, Object> data = new HashMap<>();

        ComplianceResult result = ruleEngine.auditCompliance("DAY_TRADING", data);

        assertTrue(result.isCompliant(), "Day trading should always be compliant (not restricted)");
        assertTrue(result.getSummary().contains("not restricted"),
            "Summary should indicate day trading is not restricted");
    }
}
