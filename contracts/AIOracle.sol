// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

/**
 * @title AIOracle
 * @dev Oracle contract that uses AI predictions from Sentium's AI Engine
 * 
 * This demonstrates how Solidity contracts can leverage Sentium's
 * AI capabilities through precompiled contracts.
 */
contract AIOracle {
    // AI model registry
    mapping(bytes32 => AIModel) public models;
    
    // Prediction results
    mapping(bytes32 => Prediction) public predictions;
    
    struct AIModel {
        string name;
        string modelPath;
        address owner;
        bool active;
    }
    
    struct Prediction {
        bytes32 modelId;
        bytes input;
        bytes output;
        uint256 confidence;
        uint256 timestamp;
    }
    
    event ModelRegistered(bytes32 indexed modelId, string name, address owner);
    event PredictionMade(bytes32 indexed predictionId, bytes32 modelId, uint256 confidence);
    
    /**
     * @dev Register an AI model
     * @param name Model name
     * @param modelPath Path to ONNX model file
     */
    function registerModel(string memory name, string memory modelPath) public returns (bytes32) {
        bytes32 modelId = keccak256(abi.encodePacked(name, modelPath, msg.sender, block.timestamp));
        
        models[modelId] = AIModel({
            name: name,
            modelPath: modelPath,
            owner: msg.sender,
            active: true
        });
        
        emit ModelRegistered(modelId, name, msg.sender);
        return modelId;
    }
    
    /**
     * @dev Make a prediction using an AI model
     * @param modelId Model identifier
     * @param input Input data for prediction
     * @return predictionId Prediction identifier
     */
    function predict(bytes32 modelId, bytes memory input) public returns (bytes32) {
        require(models[modelId].active, "Model not active");
        
        // Call AI precompile (hypothetical address 0x200)
        bytes memory output = callAIPrecompile(modelId, input);
        
        bytes32 predictionId = keccak256(abi.encodePacked(modelId, input, block.timestamp));
        
        predictions[predictionId] = Prediction({
            modelId: modelId,
            input: input,
            output: output,
            confidence: extractConfidence(output),
            timestamp: block.timestamp
        });
        
        emit PredictionMade(predictionId, modelId, predictions[predictionId].confidence);
        return predictionId;
    }
    
    /**
     * @dev Get prediction result
     * @param predictionId Prediction identifier
     * @return output Prediction output
     * @return confidence Confidence score (0-100)
     */
    function getPrediction(bytes32 predictionId) public view returns (bytes memory output, uint256 confidence) {
        Prediction memory pred = predictions[predictionId];
        return (pred.output, pred.confidence);
    }
    
    /**
     * @dev Call AI precompile (hypothetical implementation)
     * In production, this would call Sentium's AI Engine via a precompile
     */
    function callAIPrecompile(bytes32 modelId, bytes memory input) internal view returns (bytes memory) {
        // Prepare call data: modelId + input
        bytes memory callData = abi.encodePacked(modelId, input);
        bytes memory result = new bytes(128); // Assume max 128 bytes output
        
        assembly {
            // Call AI precompile at address 0x200 (hypothetical)
            let success := staticcall(
                gas(),
                0x200,                    // AI precompile address
                add(callData, 32),
                mload(callData),
                add(result, 32),
                128
            )
            
            if iszero(success) {
                revert(0, 0)
            }
        }
        
        return result;
    }
    
    /**
     * @dev Extract confidence score from prediction output
     */
    function extractConfidence(bytes memory output) internal pure returns (uint256) {
        if (output.length < 32) return 0;
        
        uint256 confidence;
        assembly {
            confidence := mload(add(output, 32))
        }
        
        // Normalize to 0-100
        return (confidence * 100) / type(uint256).max;
    }
}

/**
 * @title AITradingBot
 * @dev Example trading bot that uses AI predictions
 */
contract AITradingBot {
    AIOracle public oracle;
    bytes32 public priceModelId;
    
    uint256 public balance;
    uint256 public confidenceThreshold = 80; // 80% confidence required
    
    event TradeExecuted(uint256 amount, uint256 confidence);
    event TradeSkipped(uint256 confidence, string reason);
    
    constructor(address _oracle, bytes32 _priceModelId) {
        oracle = AIOracle(_oracle);
        priceModelId = _priceModelId;
    }
    
    /**
     * @dev Execute trade based on AI prediction
     * @param amount Amount to trade
     * @param marketData Current market data
     */
    function executeTrade(uint256 amount, bytes memory marketData) public {
        require(balance >= amount, "Insufficient balance");
        
        // Get AI prediction
        bytes32 predictionId = oracle.predict(priceModelId, marketData);
        (bytes memory output, uint256 confidence) = oracle.getPrediction(predictionId);
        
        // Check confidence threshold
        if (confidence < confidenceThreshold) {
            emit TradeSkipped(confidence, "Low confidence");
            return;
        }
        
        // Execute trade
        balance -= amount;
        emit TradeExecuted(amount, confidence);
    }
    
    /**
     * @dev Deposit funds
     */
    function deposit() public payable {
        balance += msg.value;
    }
    
    /**
     * @dev Update confidence threshold
     */
    function setConfidenceThreshold(uint256 _threshold) public {
        require(_threshold <= 100, "Invalid threshold");
        confidenceThreshold = _threshold;
    }
}
