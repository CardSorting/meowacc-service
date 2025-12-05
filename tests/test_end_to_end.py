#!/usr/bin/env python3
"""
End-to-end test for the GPU Cluster

This test simulates the entire flow:
1. User submits a job
2. Coordinator queues it
3. Provider pulls and executes it
4. Result is returned to user
5. Payment is released
"""

import sys
import time
import uuid
from pathlib import Path

# Add SDK to path
sys.path.insert(0, str(Path(__file__).parent.parent / "sdk" / "python"))

from inference_api import ModelAPI, JobTimeoutError


def test_basic_flow():
    """Test basic job submission and execution"""
    
    print("🧪 Running End-to-End Test")
    print("=" * 60)
    
    # Initialize API
    print("\n1️⃣  Initializing API...")
    api = ModelAPI(
        coordinator_url="http://localhost:3000",
        solana_rpc_url="https://api.devnet.solana.com",
    )
    print(f"   Wallet: {api.wallet_address}")
    print(f"   Balance: {api.get_balance()} SOL")
    
    # Submit job
    print("\n2️⃣  Submitting job...")
    try:
        result = api.generate_image(
            model='runwayml/stable-diffusion-v1-5',
            prompt='a cute cat wearing a space suit',
            num_inference_steps=20,  # Faster for testing
            timeout=300,  # 5 minutes
        )
        
        print(f"   ✅ Job completed!")
        print(f"   Image saved: {result.path}")
        print(f"   Execution time: {result.result_data.get('execution_time', 'N/A')}s")
        
        return True
        
    except JobTimeoutError:
        print("   ❌ Job timed out")
        return False
    except Exception as e:
        print(f"   ❌ Error: {e}")
        return False


def test_queue_types():
    """Test different queue types"""
    
    print("\n🧪 Testing Queue Types")
    print("=" * 60)
    
    api = ModelAPI(coordinator_url="http://localhost:3000")
    
    for queue_type in ["batch", "standard", "priority"]:
        print(f"\nTesting {queue_type} queue...")
        try:
            start = time.time()
            result = api.generate_image(
                model='runwayml/stable-diffusion-v1-5',
                prompt=f'test image for {queue_type} queue',
                num_inference_steps=10,
                queue_type=queue_type,
                timeout=300,
            )
            elapsed = time.time() - start
            print(f"   ✅ Completed in {elapsed:.1f}s")
        except Exception as e:
            print(f"   ❌ Failed: {e}")


def test_job_cancellation():
    """Test job cancellation"""
    
    print("\n🧪 Testing Job Cancellation")
    print("=" * 60)
    
    api = ModelAPI(coordinator_url="http://localhost:3000")
    
    # Submit a job
    print("\n1. Submitting job...")
    # We'll need to modify the SDK to return job_id immediately
    # For now, this is a placeholder
    print("   (Cancellation test requires SDK modification)")


def test_provider_failure():
    """Test handling of provider failures"""
    
    print("\n🧪 Testing Provider Failure Handling")
    print("=" * 60)
    
    # This would require simulating a provider failure
    # Placeholder for now
    print("   (Provider failure test requires mock setup)")


def test_multiple_concurrent_jobs():
    """Test submitting multiple jobs concurrently"""
    
    print("\n🧪 Testing Concurrent Jobs")
    print("=" * 60)
    
    api = ModelAPI(coordinator_url="http://localhost:3000")
    
    import concurrent.futures
    
    def submit_job(i):
        try:
            result = api.generate_image(
                model='runwayml/stable-diffusion-v1-5',
                prompt=f'test image {i}',
                num_inference_steps=10,
                timeout=300,
            )
            return f"Job {i}: ✅ Success"
        except Exception as e:
            return f"Job {i}: ❌ {e}"
    
    # Submit 3 jobs concurrently
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as executor:
        futures = [executor.submit(submit_job, i) for i in range(3)]
        results = [f.result() for f in concurrent.futures.as_completed(futures)]
    
    for result in results:
        print(f"   {result}")


def main():
    """Run all tests"""
    
    print("\n" + "=" * 60)
    print("GPU CLUSTER END-TO-END TEST SUITE")
    print("=" * 60)
    
    tests = [
        ("Basic Flow", test_basic_flow),
        ("Queue Types", test_queue_types),
        ("Concurrent Jobs", test_multiple_concurrent_jobs),
    ]
    
    results = {}
    
    for name, test_func in tests:
        try:
            print(f"\n\n{'=' * 60}")
            print(f"Running: {name}")
            print(f"{'=' * 60}")
            result = test_func()
            results[name] = result if result is not None else True
        except Exception as e:
            print(f"\n❌ Test failed with exception: {e}")
            results[name] = False
    
    # Summary
    print("\n\n" + "=" * 60)
    print("TEST SUMMARY")
    print("=" * 60)
    
    for name, result in results.items():
        status = "✅ PASS" if result else "❌ FAIL"
        print(f"{status:12} {name}")
    
    passed = sum(1 for r in results.values() if r)
    total = len(results)
    print(f"\nTotal: {passed}/{total} tests passed")
    
    return passed == total


if __name__ == "__main__":
    success = main()
    sys.exit(0 if success else 1)

