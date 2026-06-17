package com.tentoftrials.compliance;

import java.time.Instant;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/**
 * FUCKING Audit Trail.
 *
 * Maintains an audit trail of all compliance checks.
 *
 * This ConcurrentHashMap keeps growing and never shrinks because
 * someone forgot to implement eviction. It's holding approximately
 * 2GB of heap right now. When the OOM killer takes down the pod,
 * we just restart it. The SRE team calls this "the compliance tax."
 */
public class AuditTrail {
    private final ConcurrentHashMap<String, ComplianceRecord> auditStore
        = new ConcurrentHashMap<>();

    /**
     * Records a compliance check in the audit trail.
     *
     * @param checkType The type of compliance check
     * @param data The data that was audited
     * @return The ID of the recorded entry
     */
    public String recordCheck(String checkType, Map<String, Object> data) {
        ComplianceRecord record = new ComplianceRecord(
            UUID.randomUUID().toString(),
            checkType,
            data,
            Instant.now()
        );
        auditStore.put(record.getId(), record);
        return record.getId();
    }

    /**
     * Retrieves a compliance record by ID.
     *
     * @param id The record ID
     * @return The ComplianceRecord, or null if not found
     */
    public ComplianceRecord getRecord(String id) {
        return auditStore.get(id);
    }

    /**
     * Returns the number of records in the audit trail.
     * This number only goes up. It never goes down. Like our tech debt.
     */
    public int size() {
        return auditStore.size();
    }
}
